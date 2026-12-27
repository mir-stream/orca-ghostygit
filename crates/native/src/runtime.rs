use crate::{history::History, repository::select_git};
use history_protocol::{Fault, MAX_REPLY, MAX_REQUEST, Reply, Request, VERSION};
use rustgit_client::{cancellation::Cancellation, git::with_supervised_git};
use serde::Deserialize;
use std::{
    io::{self, Read, Write},
    path::PathBuf,
    sync::mpsc,
    thread,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    version: u8,
    root: PathBuf,
    candidates: Vec<PathBuf>,
}

fn receive(reader: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut prefix = [0; 4];
    reader.read_exact(&mut prefix)?;
    let size = u32::from_be_bytes(prefix) as usize;
    if size > MAX_REQUEST {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = vec![0; size];
    reader.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn respond(reply: &Reply) -> io::Result<()> {
    let body = serde_json::to_vec(reply)?;
    if body.len() > MAX_REPLY {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut out = io::stdout().lock();
    out.write_all(&(body.len() as u32).to_be_bytes())?;
    out.write_all(&body)?;
    out.flush()
}

pub fn serve() -> io::Result<()> {
    if std::env::args_os().nth(1).as_deref() != Some(std::ffi::OsStr::new("--stdio")) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let start: Start = serde_json::from_slice(&receive(&mut io::stdin().lock())?)?;
    if start.version != VERSION || !start.root.is_absolute() {
        return respond(&Reply::Error {
            code: Fault::Invalid,
        });
    }
    #[cfg(windows)]
    supervise_windows()?;
    let (send, requests) = mpsc::sync_channel(1);
    let token = Cancellation::new();
    let abort = token.clone();
    thread::spawn(move || {
        let mut input = io::stdin().lock();
        while let Ok(bytes) = receive(&mut input) {
            // A zero-length frame cancels the entire session, including a blocked Git command.
            if bytes.is_empty() || send.try_send(bytes).is_err() {
                abort.cancel();
                drop(send);
                // Keep EOF detection active if the supervisor dies during graceful cancellation.
                let _ = input.read_exact(&mut [0]);
                break;
            }
        }
        #[cfg(windows)]
        std::process::exit(0);
        #[cfg(unix)]
        // Only a detached child owns a private session. EOF can mean its supervisor died.
        unsafe {
            if libc::getsid(0) == libc::getpid() {
                libc::killpg(libc::getpid(), libc::SIGKILL);
            }
            abort.cancel();
        }
    });
    let git = match select_git(&start.candidates) {
        Ok(path) => path,
        Err(code) => return respond(&Reply::Error { code }),
    };
    with_supervised_git(git, || {
        let mut history = None;
        for bytes in requests {
            if token.is_cancelled() {
                break;
            }
            let result = token.run(|| {
                let request: Request =
                    serde_json::from_slice(&bytes).map_err(|_| Fault::Invalid)?;
                if history.is_none() {
                    if request != (Request::Page { cursor: 0 }) {
                        return Err(Fault::Invalid);
                    }
                    history = Some(History::open(&start.root, git)?);
                }
                history.as_mut().unwrap().read(request)
            });
            if token.is_cancelled() {
                break;
            }
            match result {
                Ok(reply) => respond(&reply)?,
                Err(code) => {
                    respond(&Reply::Error { code })?;
                    break;
                }
            }
        }
        Ok(())
    })
}

#[cfg(windows)]
fn supervise_windows() -> io::Result<()> {
    use windows_sys::Win32::System::{JobObjects::*, Threading::GetCurrentProcess};
    // The last job handle closes with the reader, even on TerminateProcess.
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(job, GetCurrentProcess()) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_over_budget_frame_before_reading_the_body() {
        let prefix = (MAX_REQUEST as u32 + 1).to_be_bytes();
        assert_eq!(
            receive(&mut prefix.as_slice()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
