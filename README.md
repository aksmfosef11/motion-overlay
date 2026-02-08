[English](README.en.md) | [한국어](README.md)

# Motion Overlay (멀미 방지 오버레이)


3D 게임이나 빠른 화면 전환 시 발생하는 멀미(Motion Sickness)를 줄여주기 위한 경량 Windows 오버레이 프로그램입니다. 순수 Win32 API를 사용하여 CPU 사용량을 최소화하였으며, 게임 성능에 영향을 주지 않습니다.

## 주요 특징

- **🚀 초경량 설계**: 에뮬레이션이나 무거운 프레임워크(egui 등) 없이 순수 Win32 API와 GDI로만 작성되어 대기 시 CPU 사용량이 0%에 가깝습니다.
- **🎯 시선 고정 효과**: 화면 중앙에 조준점(Crosshair)과 테두리 프레임(Frame)을 표시하여 뇌가 화면 주위를 안정적으로 인식하도록 도와줍니다.
- **🎨 실시간 커스터마이징**: 설정창에서 슬라이더나 숫자를 입력하는 즉시 오버레이에 반영됩니다.
- **🌈 시인성 특화 색상**: 게임 배경에서 가장 잘 보이는 Magenta, Neon Green, Cyan 색상 프리셋을 제공합니다.
- **📥 시스템 트레이**: 작업 표시줄 공간을 차지하지 않고 시스템 트레이에서 편리하게 설정창을 열 수 있습니다.
- **⌨️ 글로벌 단축키**: 게임 중에도 언제든지 오버레이를 켜고 끌 수 있습니다.

## 단축키 (Hotkeys)

| 단축키 | 기능 |
|--------|------|
| `Ctrl + Alt + O` | 오버레이 표시/숨기기 토글 |
| `Ctrl + Alt + S` | 설정 창 열기 |
| `Ctrl + Alt + Q` | 프로그램 종료 |

## 사용 방법

### 실행하기
1. `Release` 폴더 내의 `motion-overlay.exe`를 실행합니다.
2. 시스템 트레이(우측 하단)에 아이콘이 나타납니다.
3. `Ctrl + Alt + S`를 누르거나 트레이 아이콘을 클릭하여 설정을 변경하세요.

### 직접 빌드하기 (Rust)
이 프로젝트는 Windows 환경에서 빌드되어야 하며, `x86_64-pc-windows-gnu` 또는 `x86_64-pc-windows-msvc` 타겟을 지원합니다.

```powershell
# 빌드 실행
cargo build --release
```

## 설정 항목

- **Crosshair (조준점)**: 중앙 점의 크기와 굵기를 조절하여 시선을 고정합니다.
- **Frame (테두리)**: 화면 가장자리에 얇은 프레임을 표시하여 화면의 움직임 속에서도 안정감을 줍니다.
- **Opacity (투명도)**: 프레임의 투명도를 조절하여 게임 몰입도를 유지하면서 멀미 방지 효과를 줍니다.

## 기술 스택

- **Language**: Rust
- **API**: Pure Win32 API (winapi crate)
- **Graphics**: Win32 GDI (Layered Windows)
- **Settings Storage**: JSON

## 라이선스

MIT License
