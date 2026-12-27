# GPUI History Lab

[Project overview](../../README.md) · [이식 계획](../../docs/plan.ko.md) · [실험 결과](RESEARCH.md)

Orca Desktop 안에서 Rust와 GPUI 0.3으로 만든 Git 히스토리 화면을 실행하는 실험입니다. UI는 Wasm에서 그립니다. JavaScript는 Orca 문서와 테마를 받아 Rust에 전달하고, 로딩과 오류 표시를 담당합니다. Orca 본체를 수정할 필요가 없습니다.

![Orca Desktop의 중앙 편집기에 열린 GPUI 커밋 그래프와 변경 내용](./evidence/orca-editor.png)

**샘플 데이터만 표시합니다.** 커밋 목록과 diff는 합성 데이터입니다. 플러그인은 Git 명령을 실행하지 않습니다. 워커와 추가 권한이 없으며, 편집기로 연 `.gpui-log` 문서의 내용은 Orca가 플러그인에 전달합니다.

[실험 결과와 한계](./RESEARCH.md)에는 GhostyGit 원본 두 모듈의 Wasm 실행, 별도 네이티브 Rust 왕복 실험, 메모리 측정, 취소 동작을 정리했습니다. 두 실험 모두 기본 플러그인과 분리했습니다.

## 먼저 열어 보기

실행 환경은 격리 프레임이 활성화된 Orca Desktop입니다. 매니페스트의 최소 버전은 `1.4.248`이며 검증에 사용한 환경은 [연구 노트](./RESEARCH.md)에 기록했습니다. 이미 만든 `gpui-history-lab.zip`이 있으면 압축을 푼 뒤 `orca-plugin.json`이 들어 있는 **gpui-history-lab 폴더**를 사용하세요. 이 경우 Rust와 Node 설치는 필요 없습니다.

1. Orca의 **Settings → Plugins → Development folders**에 해당 폴더를 추가합니다. 직접 빌드했다면 `dist/gpui-history-lab`을 선택합니다. `plugin/`은 빌드 전 소스입니다.
2. **GPUI History Lab**의 요청 내역을 확인합니다. 실행 방식은 `sandboxed-ui`이며 권한 목록은 비어 있습니다. 패널, `.gpui-log` 편집기, 새 파일 템플릿이 표시됩니다. 개발 폴더 승인 후에는 같은 권한 범위의 파일 변경이 자동 반영되므로 본인이 관리하는 폴더를 사용하세요.
3. 작업 공간을 연 뒤 아래에서 원하는 방법을 고릅니다.

| 열기               | 사용 방법                                                                                   | 파일 생성                                                                              |
| ------------------ | ------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| 오른쪽 패널        | 오른쪽 사이드바에서 **History Lab** 선택                                                    | 없음                                                                                   |
| 넓은 화면으로 체험 | **Floating Workspace**를 열어 그 안의 `+` 메뉴에서 **GPUI history sample (.gpui-log)** 선택 | Orca 프로필의 `floating-workspace` 아래                                                |
| 일반 편집기 탭     | 일반 작업 공간의 `+` 메뉴에서 같은 항목 선택                                                | 작업 공간 루트에 `untitled.gpui-log` 생성. Git 프로젝트에서는 미추적 파일이 될 수 있음 |

`+` 메뉴의 상단 아이콘에 마우스를 올리면 항목 이름이 보입니다. 기본 플로팅 메뉴에서는 새 Markdown 옆의 파일 아이콘입니다. [플로팅 화면](./evidence/floating.png)

직접 파일을 만들고 싶지 않다면 패널로 시작하세요. 일반 편집기에서는 기존 샘플 문서를 다시 열어도 됩니다. 실험 후에는 개발 폴더 등록을 해제하고 직접 만든 샘플 문서만 정리하세요.

CLI로도 동일한 폴더를 검토하고 등록할 수 있습니다. 아래 명령은 저장소의 `labs/history`에서 실행합니다. Linux 데스크톱에서는 Orca CLI 이름을 확인하세요. 스크린 리더와 충돌하는 환경에서는 `orca-ide`를 사용하세요.

```sh
orca plugin inspect ./dist/gpui-history-lab --json
orca plugin dev load ./dist/gpui-history-lab --json
```

처음에 `approval_required`가 나오면 요청 내역을 확인한 뒤 현재 출력에 있는 승인 명령을 사용하세요. 등록을 해제할 때는 `orca plugin dev unload ./dist/gpui-history-lab --json`을 실행합니다.

## 1분 체험

- **그래프와 diff** — 5번째 행 `한글 검색 결과의 순서 유지`를 선택하세요. 넓은 창에서는 오른쪽에 변경 내용이 열립니다. `Split diff` 또는 Enter로 전후를 비교하고 Esc로 돌아옵니다. [비교 화면](./evidence/split-diff.png)
- **좁은 패널** — 행을 누르면 상세 화면으로 바뀝니다. `← History` 또는 Esc로 목록에 돌아옵니다. 패널을 숨겼다가 다시 열면 새로 시작합니다. [패널 화면](./evidence/sidebar.png)
- **검색** — 화면을 클릭한 뒤 `/` 또는 `Find`를 사용합니다. 제목, 작성자, 경로에서 `한글`이나 `cache`를 찾아보세요. Enter는 다음 일치 항목, Esc는 검색 종료입니다. [한글 입력](./evidence/ime.png)
- **탐색** — ↑와 ↓, Page Up과 Page Down, Home과 End를 지원합니다. `First parent`를 고르면 기본 10,000행 중 6,250행이 남습니다. `All branches`로 돌아갑니다.
- **큰 목록** — 샘플 문서의 Source 보기에서 아래처럼 바꾸고 저장한 뒤 플러그인 보기로 돌아오세요. 목록을 클릭하고 End를 누르면 마지막 행으로 이동합니다. [100,000번째 행](./evidence/100k.png)

```json
{
  "format": "gpui-history-demo/1",
  "repository": "바다",
  "rows": 100000
}
```

`repository`는 표시 이름입니다. 실제 경로를 넣을 필요가 없습니다. 문서는 4,096 UTF-16 코드 단위 미만, 이름은 공백만으로 구성되지 않은 1~60 코드 단위, `rows`는 1~100,000 사이 정수로 제한했습니다. 유효하지 않은 문서는 Source에서 수정하면 같은 탭에서 복구됩니다. 샘플은 32개 제목과 16행 분기 패턴을 반복합니다. [샘플 원본](./plugin/atlas.gpui-log)

## 직접 빌드

Node.js 24, rustup, `wasm-bindgen-cli`를 사용했습니다. 이 디렉터리는 독립된 Cargo 워크스페이스입니다. 아래 명령은 저장소 루트에서 시작합니다. 처음 빌드할 때 Cargo 의존성과 [Geist 글꼴](https://github.com/vercel/geist-font/tree/d07fbc10040381664adb11ca590ba9402ee1914c)을 내려받습니다. 글꼴은 빌드 단계에서 SHA-256을 대조하고 패키지에 포함합니다. 실행 중에는 외부 서버가 필요 없습니다.

```sh
cd labs/history
rustup toolchain install 1.100.1 --profile minimal --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
node build.mjs
orca plugin validate ./dist/gpui-history-lab --json
orca plugin check ./dist/gpui-history-lab --json
```

일반 빌드의 Wasm에는 로컬 Cargo 캐시의 절대 경로가 포함될 수 있습니다. [빌드 경로 치환 방법](../../CONTRIBUTING.md#build-privacy)을 참고하세요. 외부 배포 전에는 [사용 조건과 고지](../../THIRD_PARTY.md)를 확인해야 합니다.

더 작은 파일을 만들 때는 Binaryen의 `wasm-opt`를 PATH에 두고 `node build.mjs --optimize`를 실행하세요. 실험에 사용한 Binaryen은 [version_134.a](https://github.com/WebAssembly/binaryen/releases/tag/version_134.a)입니다. 두 빌드 모두 같은 출력 폴더를 교체합니다. 샘플 문서를 출력 폴더 안에 저장하지 마세요.

| 증상                   | 확인할 곳                                                                                                                                                    |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 파일이 Source로만 열림 | Desktop의 격리 프레임과 플러그인 승인을 확인합니다. 브라우저 클라이언트에서는 이 편집기가 제공되지 않습니다.                                                 |
| 시작 화면에서 멈춤     | 등록한 폴더에 `history.js`, `history_bg.wasm`과 글꼴 세 개가 있는지 확인합니다. `orca plugin logs local.gpui-history-lab --json`에서 로딩 오류를 확인합니다. |
| 그래픽 초기화 실패     | WebGPU와 WebGL2 중 하나가 필요합니다. 하드웨어 가속 설정을 확인한 뒤 다시 여세요. [WebGL2 실행 화면](./evidence/webgl2.png)                                  |
| 바인딩 버전 오류       | `wasm-bindgen --version`이 `0.2.130`인지 확인합니다. 일반 빌드에는 `wasm-opt`가 필요 없습니다.                                                               |

## 코드 위치

| 파일                                                                         | 역할                                                             |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| [orca-plugin.json](./plugin/orca-plugin.json), [boot.js](./plugin/boot.js)   | Orca 등록과 문서·테마 연결, 패키지 내부 리소스 읽기              |
| [lib.rs](./src/lib.rs)                                                       | GPUI Web 초기화, 글꼴 등록, 비동기 창 생성과 갱신                |
| [view.rs](./src/view.rs), [find.rs](./src/view/find.rs)                      | 가상 목록, 상세 보기, 키보드와 IME 입력                          |
| [graph.rs](./src/graph.rs), [fixture.rs](./src/fixture.rs)                   | 샘플 분기선 그리기와 합성 데이터                                 |
| [probes/graph.mjs](./probes/graph.mjs), [probes/graph.rs](./probes/graph.rs) | 별도 로컬 체크아웃의 GhostyGit 계산 코드를 검증하는 선택 실험    |
| [build.mjs](./build.mjs)                                                     | Rust 빌드, 바인딩 생성, 글꼴과 라이선스 수집, Wasm 검증과 패키징 |
