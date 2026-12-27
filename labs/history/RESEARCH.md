# GhostyGit의 Rust UI를 Orca에서 실행할 수 있을까?

2026-12-23 당시 실험 기록 · [실행 가이드](./README.md) · [측정 원본과 패키지 해시](./evidence/measurements.json)

**GPUI 0.3으로 작성한 Rust 화면을 Orca Desktop의 플러그인에서 실행할 수 있다.** Orca 본체와 GPUI에 패치를 적용하지 않았다. GhostyGit의 그래프 계산 모듈 두 개도 별도 Wasm에서 실행했다. 원본 앱 전체를 빌드하거나 Git 저장소에 연결하는 작업은 이번 범위에서 제외했다.

| 실험                                              | 직접 확인한 범위                                                                                 | 기본 ZIP 포함                                         |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------------ | ----------------------------------------------------- |
| [History Lab](./evidence/orca-editor.png)         | GPUI 가상 목록, 분기선, 상세·분할 diff, 검색, 한글 조합, 테마와 리사이즈                         | 포함. 샌드박스 UI만 실행                              |
| [GhostyGit 원본 계산](./probes/graph.rs)          | 별도 Wasm이 원본 그래프를 10만 행까지 계산. Node와 Orca 브라우저 Web Worker에서 결과 대조        | 제외. 외부 체크아웃에 연결하는 실험 소스만 보관       |
| [네이티브 Rust 왕복](./evidence/native-probe.png) | 임시 프로필에서 GPUI Wasm → Orca → Node → Rust 실행 파일 → GPUI. 200건의 레코드와 취소 동작 확인 | 제외. 전체 권한 워커와 실행 파일은 임시 실험에만 사용 |

세 실험의 데이터는 모두 합성했다. 기본 화면의 분기선은 [정해진 패턴](./src/graph.rs)을 그린다. 원본 그래프 실험은 계산 결과를 비교하고, 네이티브 실험은 레코드가 화면까지 도달하는지 확인했다. 후속 [설계](../../docs/architecture.md)와 [호환성 실험](../compat/README.md)은 이 기록과 별개다.

## 1. 실제 Orca에서 동작한 경로

```text
오른쪽 패널    panel.html  ─ 패키지 내부 atlas.gpui-log ─┐
중앙 편집기    editor.html ─ orca.document.onDidChange ──┤
Orca 테마                  ─ theme 이벤트, CSS 토큰 ─────┘
                                   ↓
                     boot.js + wasm-bindgen
                                   ↓
                  Rust / GPUI 0.3 / 한 개의 창
                     WebGPU → WebGL2 → 오류 안내
```

- **호스트** — [격리 프레임 계약](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-isolated-frames.md)에 따라 같은 플러그인 출처에서 모듈, Wasm, 글꼴을 읽는다. 실제 응답은 `200 application/wasm`이었다. CSP에 `wasm-unsafe-eval`이 있다. 별도 웹 서버나 CDN 없이 실행했다. Orca는 선언된 편집기 진입 경로에 문서 API를 주므로, 같은 HTML을 빌드할 때 두 파일명으로 만든다.
- **스레드** — `isSecureContext=true`, `crossOriginIsolated=false`, `SharedArrayBuffer` 미제공을 관측했다. [GPUI 웹 문서](https://gpui.rs/docs/platforms/web/)의 기본 멀티스레드 경로는 공유 메모리와 추가 헤더가 필요하다. [Cargo.toml](./Cargo.toml)에서 기본 기능을 끄고 [WebPlatform](./src/lib.rs)을 단일 스레드로 시작했다. 독립 Web Worker는 공유 메모리 없이 동작했다.
- **표시와 입력** — `uniform_list`가 보이는 행을 만들고 `canvas`가 곡선을 그린다. 760 CSS px부터 목록 옆에 상세를 배치하며, 상세 전체 화면은 720 px부터 전후를 나란히 놓는다. Geist와 Geist Mono를 패키지 안에서 읽고, [EmojiAndCjk](https://github.com/zed-industries/gpui/blob/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui_platform_web/src/canvas_fallback.rs#L18-L26)로 브라우저의 한글 글꼴을 사용한다. 입력은 GPUI `EntityInputHandler`에서 UTF-16 기준으로 처리했다.
- **파일 위치** — 우측 패널을 열고 닫아도 작업 폴더가 변하지 않았다. 일반 `+` 메뉴는 프로젝트 루트에 샘플을 생성한다. [플로팅 워크스페이스](./evidence/floating.png)의 실제 `+` 아이콘으로 열면 Orca 프로필 아래 `floating-workspace/untitled.gpui-log`에 생성된다. 이때 임시 저장소의 `git status --porcelain` 결과는 비어 있었다. [대상 선택](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/renderer/src/store/slices/tabs/tab-group-state.ts)과 [파일 생성 코드](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/renderer/src/store/slices/editor/opening/untitled-file-creation.ts)를 함께 확인했다.

| 검증                            | 관측                                                                                                                                                  |
| ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| WebGPU                          | 1,152×806 편집기에서 2,304×1,612 캔버스. 패널 349×840, 축소한 편집기 489×626에서도 렌더링                                                             |
| 그래픽 대체 경로                | 임시 복사본에서 `navigator.gpu`를 끄면 플로팅 편집기가 [WebGL2](./evidence/webgl2.png)로 전환. 두 3D 컨텍스트를 모두 차단한 패널에서는 오류 안내 표시 |
| 입력과 테마                     | 행 선택, 휠, 방향키, Home/End, Enter/Esc, 첫 번째 부모 필터, [분할 비교](./evidence/split-diff.png), 실행 중 다크 → 라이트 변경                       |
| [한글 입력](./evidence/ime.png) | CDP로 `ㅎ → 하 → 한 → 한그 → 한글` 조합 후 확정. 중복 없이 `한글` 한 번이 남고 Enter로 다음 결과 이동                                                 |
| 외부 문서 변경                  | 깨진 JSON → 1행 → 범위 밖 100,001행 → 정상 100,000행을 같은 편집기에서 처리. 오류 두 번과 복구 두 번 확인                                             |
| [큰 목록](./evidence/100k.png)  | End로 100,000번째 행에 도달. 첫 번째 부모 필터 적용 시 62,500행. 제목과 diff는 반복 패턴이고 실제 로그 전체를 메모리에 보관하지 않음                  |
| 수명과 작업 공간                | 패널을 숨기면 해당 게스트가 사라지고 다시 열면 새 게스트가 생김. Git 작업 트리, Git 정보가 없는 로컬 폴더, 플로팅 편집기에서 실행                     |

## 2. GhostyGit 원본에서 검증한 부분

[GhostyGit 0a8628f](https://github.com/W0lfEnd/GhostyGit/tree/0a8628f232b01fed2539036a098e4100e809c33f)를 기준으로 [graph.rs](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/graph.rs)와 [references.rs](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/references.rs) 두 파일을 수정 없이 컴파일했다. 원본의 `git::Commit`에서 그래프가 읽는 `id`, `parents`, `decorations` 세 필드만 실험용 입력 타입으로 제공했다. 원본 빌드 스크립트와 Git 실행 코드는 호출하지 않았다.

```sh
cd labs/history
node probes/graph.mjs /path/to/GhostyGit
```

[실험 스크립트](./probes/graph.mjs)는 로컬 체크아웃의 두 파일을 해시로 확인하고 임시 폴더에서 `rustc`로 빌드한다. Rust와 `wasm32-unknown-unknown` 타깃만 필요하다. Node가 Wasm을 실행한 뒤 임시 파일을 정리한다. 두 번째 인수에 **존재하지 않는** 출력 파일 경로를 지정하면 개인 실험용 모듈을 남길 수 있다. 기본 패키지에는 넣지 않는다.

| 조건                                 | 관측                                                                                                            |
| ------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| 합성 DAG 100,000건                   | 겹치는 분기, 18,750개 병합, 로컬·원격·태그·한글 참조 포함                                                       |
| 200건씩 500페이지, 같은 `Graph` 유지 | 일괄 계산과 모든 행이 일치                                                                                      |
| 127건씩, 마지막 불완전 페이지 포함   | 일괄 계산과 모든 행이 일치                                                                                      |
| 200건마다 `Graph` 초기화             | 첫 차이가 201번째 행에서 발생                                                                                   |
| 독립 Wasm                            | 43,485바이트, 호스트 import 0개. 200건씩 처리하고 페이지를 버리는 별도 인스턴스의 선형 메모리는 1,245,184바이트 |

비교 대상은 각 행의 레인, 색상, 참조 표시와 세 종류의 연결 배열 모두다. `compare`는 기준 결과를 보관하므로 위 선형 메모리 수치는 `stream`만 실행한 별도 인스턴스에서 읽었다. Orca의 임시 샌드박스 패널에서도 모듈 Worker가 `WebAssembly.instantiateStreaming(fetch('./graph.wasm'))`으로 로드해 같은 결과를 반환했다. 10만 행 생성과 순차 계산은 한 번의 관측에서 50.9ms였다. 실제 저장소 I/O와 렌더링은 이 시간에서 빠져 있다.

**시사점** — 원본 그래프의 계산 상태는 페이지 경계를 넘는다. 임의 위치로 이동할 때 어떤 이전 상태에서 이어 갈지 정해야 한다. 201번째 행의 차이는 이 판단을 검증할 수 있는 반례다. 임의의 복잡한 저장소, 정렬과 숨긴 부모 투영, 이력 재작성까지 검증한 범위는 아니다.

## 3. 네이티브 Rust 왕복

별도로 승인한 임시 프로필에서 자체 작성한 합성 데이터 전용 `trusted-worker`를 시험했다. 기본 ZIP에는 `main`, Node 워커, 네이티브 실행 파일이 없다. **브라우저 Web Worker와 Orca의 trusted-worker는 권한이 다르다.** 후자는 추가 capability 목록이 비어 있어도 데스크톱 사용자 권한으로 실행된다. [Orca 워커 계약](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-authoring.md#panels-workers-and-data)

1. 실험용 GPUI Wasm에서 `js_sys::Function`으로 200건을 요청하고 `JsFuture`로 기다렸다. JS는 `window.orca.plugin.request('fixture.page', { limit })`로 전달했다.
2. Node가 `orca.panels.handle`로 받아 정수 범위를 확인하고, 패키지의 고정된 실행 파일 하나를 `execFile`로 실행했다. `signal`, 5초 제한, 2MiB stdout 상한을 지정했다. 외부 셸이나 실제 저장소는 사용하지 않았다.
3. 임시 네이티브 Rust 프로그램은 JSON으로 합성 레코드, 저장소 표시 이름, 길이 조절용 문자열을 stdout에 출력했다. 별도 용량 실험에서는 요청마다 프로세스를 새로 시작했다.
4. Rust Wasm이 역직렬화한 200개 레코드의 ID, 한글 제목, 작성자, 날짜를 모두 검증했다. [목록과 상세](./evidence/native-probe.png)에 응답의 ID, 제목, 작성자를 표시했다. 분기선과 diff에는 기존 샘플을 유지했다.

| 요청 순서                 | 응답 JSON의 UTF-8 바이트 수 | 결과                   |
| ------------------------- | --------------------------: | ---------------------- |
| 200건                     |                      18,342 | 성공                   |
| 같은 페이지에 256KiB 추가 |                     280,486 | 성공                   |
| 896KiB 추가               |                     935,846 | 편집기와 패널에서 성공 |
| 1MiB 추가                 |              1,066,918 예상 | `too_large`            |
| 200건 재요청              |                      18,342 | 같은 워커에서 성공     |

표의 길이는 JSON을 다시 인코딩한 값이다. Orca는 [구조화 복제 크기](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/frames/plugin-panel-message-budget.ts)를 별도로 계산한다. 935,846바이트 예시의 계산값은 934,648바이트였다. [요청](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/frames/plugin-frame-bridge.ts) 64KiB, [응답](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/workers/plugin-panel-bridge-protocol.ts) 1MiB, 워커의 단방향 알림 256KiB, 응답·알림당 객체와 배열 합계 10,000개, 깊이 100 한도가 있다. 시간 제한은 기본 30초, 최대 120초다.

### 패널을 숨길 때 주의할 점

2.5초 동안 대기하는 합성 요청으로 종료 조건을 분리했다. 워커에서 시작·완료·중단 횟수와 자식의 종료 신호를 기록하고 열린 편집기에서 조회했다.

- `timeoutMs: 300`을 주면 `timeout` 응답과 함께 핸들러가 중단되고 자식이 종료됐다. 실행 중인 자식이 0개가 됐다.
- 같은 요청을 패널에서 시작하고 실행 중임을 확인한 뒤 오른쪽 사이드바를 닫았다. 750ms 뒤 해당 게스트는 사라졌지만 자식은 1개 남았다. 2,850ms 뒤 완료 횟수만 늘었고 추가 중단은 없었다. 이후 편집기에서 정상 요청이 성공했다.

이 리비전의 [패널 구독 해제](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/main/ipc/plugins/plugin-panel-push-ipc.ts)는 푸시 채널을 닫는다. [요청 중단](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/main/plugins/panels/plugin-panel-bridge.ts)은 세션 종료와 연결된다. 화면이 사라진 순간을 취소 보장으로 간주하기 어렵다. 장시간 작업에는 제한 시간과 명시적 취소, 오래된 응답을 버리는 기준이 필요하다. **이 실험에 실제 Git 쓰기 작업은 없다.**

## 4. 크기와 메모리

수치와 해시는 당시 패키지의 기록이다. 이 저장소에는 빌드 결과물을 넣지 않았다.

| 최종 빌드                                |    바이트 |  MiB |
| ---------------------------------------- | --------: | ---: |
| `wasm-bindgen`을 거친 모듈               | 9,669,844 | 9.22 |
| `wasm-opt -Oz` 적용                      | 8,493,315 | 8.10 |
| 글꼴·JS·매니페스트 등을 포함한 12개 파일 | 9,081,883 | 8.66 |
| ZIP                                      | 3,472,847 | 3.31 |

최적화로 모듈 크기가 약 12.2% 줄었다. [파일별 제한](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/shared/plugins/frames/plugin-frame-entry-limits.ts)은 Wasm 16MiB, 스트리밍 글꼴 32MiB이며 [전체 트리](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/src/main/plugins/artifacts/plugin-content-hash.ts)는 50MiB다. 현재 단일 Wasm 파일에 약 7.9MiB의 여유가 있다. 추가 UI와 아이콘·글꼴·네이티브 바이너리를 포함한 크기는 별도 측정 대상이다.

**당시 최종 ZIP을 푼 패키지로 3회 측정한 중앙값**이다. 매번 새 임시 프로필을 사용했다. 대조군은 같은 매니페스트와 화면 크기에서 GPUI를 시작하지 않은 빈 HTML로 별도 3회 측정했다.

| 상태                         | 해당 렌더러의 물리 메모리 | Wasm 선형 메모리 |
| ---------------------------- | ------------------------: | ---------------: |
| 빈 편집기                    |                  16.49MiB |             없음 |
| 편집기 10,000행              |                  93.52MiB |          8.88MiB |
| 100,000행으로 바꾼 뒤 End    |                  94.38MiB |          8.88MiB |
| Home / End 왕복 16회 후      |                  94.41MiB |          8.88MiB |
| 패널도 함께 연 상태의 편집기 |                  95.92MiB |          8.88MiB |
| 같은 시점의 별도 패널 렌더러 |                  89.42MiB |          7.25MiB |

이 실험에서는 9만 행 추가보다 화면을 하나 더 여는 비용이 컸다. 패널과 편집기가 동시에 열리면 서로 다른 프로세스와 Wasm 인스턴스가 생겼다. 먼저 한 화면만 열어도 큰 목록 체험에는 충분하다.

- macOS에서 게스트의 `webContents.getOSProcessId()`에 대해 `proc_pid_rusage`의 `ri_phys_footprint`를 읽었다. GPU 프로세스, Orca 본체, 워커를 포함한 시스템 전체 메모리 변화는 측정하지 않았다. RSS는 별도 수치로 [측정 파일](./evidence/measurements.json)에 남겼다.
- 선형 메모리는 렌더링 후 모듈의 `memory.buffer.byteLength`를 읽었다. 초기 콜백의 `initialLinearBytes`와 시점이 다르며 실제 사용 중인 힙 크기를 나타내지 않는다.
- 편집기의 `readyMs`는 61, 62, 56ms였다. `boot.js` 시작부터 창을 얻고 갱신 함수를 연결하기까지의 시간이다. 클릭부터 첫 화면 표시까지의 시간이나 FPS, 실제 Git 조회 지연은 측정하지 않았다.
- 비교 대상은 동일한 macOS 환경의 임시 게스트다. GhostyGit의 Windows 네이티브 메모리 수치와 직접 비교할 수 없다. 가상 목록의 저비용 탐색이 실제 DAG의 저장·검색 비용까지 설명하지 않는다.

## 5. 실제 이식 논의에 남은 항목

| 항목               | 현 시점의 근거와 남은 질문                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| GPUI 버전          | [원본 Cargo.toml](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/Cargo.toml#L13-L17)은 GPUI 0.2.2에 고정돼 있다. [기존 목록과 그래프 그리기](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/ui.rs#L3652-L3694)의 `uniform_list`와 `canvas` 개념은 재현했다. [0.3 창 생성](https://github.com/zed-industries/gpui/blob/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui/src/app.rs#L1768-L1796)은 비동기다. 원본 UI 전체의 컴파일과 마이그레이션 규모는 미확정이다.                                                                         |
| 추가 창과 대화상자 | 원본 `src`에서 `.open_window(`를 20개 파일 31곳에서 찾았다. 메인 창도 포함한 호출 위치 수다. [GPUI Web](https://github.com/zed-industries/gpui/blob/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui_platform_web/src/platform.rs#L106-L124)은 한 인스턴스에 최상위 창 하나를 허용한다. [팝업을 쓰는 흐름](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/push_ui.rs#L465-L506)을 같은 창 안에서 표현할 수 있는지 봐야 한다.                                                                                                                                                   |
| 네이티브 기능      | [UI가 시작하는 워커](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/ui.rs#L492)에는 [스레드, 공유 상태와 경로](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/worker.rs)가 있다. [파일 감시](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/watch.rs), 메모리 매핑과 Git 프로세스까지 동일한 방식으로 Wasm에 옮기기 어렵다. [Rust 타깃 문서](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html)에 따르면 기본 `std::fs`와 `thread::spawn`을 이 환경에서 사용할 수 없다. |
| 메시지 크기        | [원본 Git 코드](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/src/git.rs#L13-L16)는 로그 페이지 200건과 diff 2MiB 상한을 사용한다. 긴 제목, 파일 경로, 연결 배열은 200건 안에서도 예산을 넘을 수 있다. 이후 [단일 헝크 실험](../../docs/evidence.md#standalone-source-and-git-probes-2026-12-27)에서 헝크 내부도 행 단위로 나눌 필요를 확인했다.                                                                                                                                                                                                                                                                                                      |
| 원격과 모바일      | [공개 호스트 API](https://github.com/stablyai/orca/blob/6584648a984ad5a0f6209a01ff0fd695f3b6da6d/docs/reference/plugin-host-api.md)에는 워크스페이스의 종류와 호스트 정보가 있지만 범용 Git 호출 API가 없다. Node 워커는 데스크톱에서 실행된다. SSH·WSL·페어링된 머신의 경로를 로컬 Git에 넘길 수 있다고 가정하지 않았다. 웹·모바일 클라이언트의 격리 프레임도 검증 범위 밖이다.                                                                                                                                                                                                                                                                                                                    |
| 배포와 권리        | 조사한 [GhostyGit 트리](https://github.com/W0lfEnd/GhostyGit/tree/0a8628f232b01fed2539036a098e4100e809c33f)에서 프로젝트 전체의 재배포 조건을 명시하는 라이선스를 확인하지 못했다. [제3자 고지](https://github.com/W0lfEnd/GhostyGit/blob/0a8628f232b01fed2539036a098e4100e809c33f/THIRD_PARTY_NOTICES.md)와 별도로 원본 코드·자산 사용 조건을 확인해야 한다. 기본 ZIP에는 자체 샘플과 GPUI 및 Geist 라이선스가 들어 있다. 외부 배포를 위한 의존성 고지 검토나 네이티브 바이너리 서명은 수행하지 않았다.                                                                                                                   |

## 검증 환경과 재현 범위

- Orca 로컬 리비전 `6a8b124fe779e55b3d43230dd6e29a5229d35aa9`을 별도 복사본에서 E2E 모드로 빌드했다. 링크는 인용한 파일의 내용이 같은 [공개 부모 커밋](https://github.com/stablyai/orca/tree/6584648a984ad5a0f6209a01ff0fd695f3b6da6d)을 가리킨다. Electron 45.6.1, Chromium 156.0.8078.129, macOS 26.7.3 arm64를 사용했다. 설치된 CLI 1.4.319는 플러그인 검증에 썼다. 기존 사용자 프로필이나 설치된 앱의 UI를 시험 대상으로 사용하지 않았다.
- `ORCA_BACKGROUND_LAUNCH=1`, 1,440×900 CSS px, DPR 2, 숨긴 창과 합성 프로젝트로 실행하고 Playwright CDP로 캡처했다. WebGL2 전용 조건에서 사이드바에 CDP를 연결할 때 대상이 닫혀 해당 조합은 판정에서 제외했다. WebGL2 렌더링은 플로팅 편집기에서 확인했다. 실제 운영체제의 IME 후보 창, 시스템 포커스와 단축키 충돌, 스크린 리더, Windows와 Linux 드라이버, 장시간 안정성은 확인하지 않았다.
- Rust 1.100.1, GPUI 계열 0.3.0, wasm-bindgen 0.2.130, Node 24.16.0, Binaryen 134.a. 최종 빌드에서는 Rust 컴파일 시 Cargo 레지스트리 소스의 절대 경로를 `--remap-path-prefix`로 `registry`에 치환했다. 도구 버전과 경로에 따라 파일 크기와 해시가 달라질 수 있다.
- ZIP 무결성, 압축을 푼 디렉터리와 출력물의 바이트 일치, `orca plugin validate`, `check`, `inspect`를 확인했다. `check`의 HTML 패널 결과는 빈 목록이므로 패널과 편집기 양쪽을 실제 Desktop에서도 열었다.
