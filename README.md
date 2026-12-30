[English](README.en.md) | [한국어](README.md)

# Motion Overlay

**FPS 게임의 3D 멀미를 줄이기 위한 Windows 오버레이입니다.** 시점을 돌릴 때만 화면 양옆에 움직이지 않는 점을 옅게 띄우고, 화면 중앙은 가리지 않습니다. 멀미 연구에서 쓰인 방식과 설정값을 따랐습니다.

| 가만히 있거나 조준할 때 | 시점을 돌릴 때 |
|:---:|:---:|
| ![아무것도 표시되지 않은 화면](docs/still.png) | ![양옆에 옅은 점이 나타난 화면](docs/turning.png) |

<sub>직접 그린 배경에 이 프로그램의 점을 합성한 예시입니다(27인치 모니터, 60cm 거리, 가장 진할 때). 배경의 흐림은 회전을 나타낸 것이며 프로그램이 만드는 효과가 아닙니다.</sub>

- **화면을 거의 가리지 않습니다.** 평소에는 보이지 않고, 가장 진할 때도 화면의 약 5%만 가립니다.
- **조작을 방해하지 않습니다.** 클릭은 그대로 게임에 전달되고, 짧은 플릭에는 반응하지 않아 깜빡이지 않습니다.
- **게임을 건드리지 않습니다.** 마우스 움직임과 지금 떠 있는 창만 확인하고, 게임 메모리나 화면은 읽지 않습니다.
- **모두 바꿀 수 있습니다.** 바꾼 뒤에도 버튼 하나로 논문에서 쓴 값으로 되돌립니다.

> 이 프로그램 자체의 효과는 아직 검증되지 않았습니다. 근거가 된 연구와 한계는 [과학적 근거](#과학적-근거)에 정리했습니다.

## 시작하기

1. [최신 릴리스](https://github.com/aksmfosef11/motion-overlay/releases/latest)에서 `motion-overlay.exe`를 받아 실행합니다. 설치는 필요 없고, 처음 실행하면 설정 창이 열립니다.
2. 설정 창에서 **눈과 화면 거리**를 맞추고 저장합니다.
3. 게임을 **테두리 없는 창 모드**로 실행하고 시점을 돌려 봅니다. 독점 전체 화면에서는 보이지 않습니다.

<sub>Windows가 'PC를 보호했습니다'라며 막으면 '추가 정보' → '실행'을 누르세요. 코드 서명이 없는 프로그램에 나타나는 경고입니다. 직접 빌드하려면 [개발](#개발)을 참고하세요.</sub>

| 단축키 | 기능 |
|--------|------|
| `Ctrl + Alt + O` | 켜기/끄기 |
| `Ctrl + Alt + S` | 설정 창 열기 (트레이 아이콘을 클릭해도 됩니다) |
| `Ctrl + Alt + Q` | 종료 |

## 설정

<img src="docs/settings.png" alt="설정 창" width="330" align="right">

- **모양**: 점(기본), 수평선(가장 덜 가림), 비네트(가장자리가 어두워짐). 바꾸면 그 모양의 논문 값이 적용됩니다.
- **비우는 중앙 / 최대 농도 지점**: 점이 시작되는 곳과 가장 진해지는 곳입니다. 효과가 부족하면 낮추고, 거슬리면 높이세요.
- **평소 농도 / 회전 시 농도**: 가만히 있을 때와 빠르게 돌 때의 농도입니다.
- **점 밀도 / 점 크기 / 흰 점**: 어두운 게임에서 검은 점이 안 보이면 '점의 절반을 흰색으로'를 켜세요.
- **눈과 화면 거리**: 시야각을 화면 크기로 바꾸는 기준입니다. 모니터 크기는 자동으로 읽습니다.
- **회전 민감도**: 천천히 돌려도 나타나게 하려면 높이세요. 기본값은 800 DPI, 40cm/360° 기준입니다.
- **중앙 조준점**: 기본으로 꺼져 있습니다. 조준점 오버레이를 금지하는 게임에서는 켜지 마세요.

<br clear="right">

### 게임 쪽 설정

- **화면 흔들림은 끄세요.** 화면이 진동하면 멀미가 심해집니다 [2].
- **시야각(FOV)은 정답으로 밝혀진 값이 없습니다.** 지금 값이 괜찮으면 그대로 두고, 어지러우면 5씩 낮춰 보세요. 헤드셋 연구에서는 게임 시야각이 화면이 실제로 차지하는 각도와 크게 다르면 넓든 좁든 멀미가 늘었습니다 [13].

심한 어지럼증이 계속되면 게임을 멈추고 쉬세요.

## 문제 해결

- **게임에서 반응이 없어요**: 게임을 관리자 권한으로 실행했다면 이 프로그램도 관리자 권한으로 실행하세요. 커서를 완전히 숨기지 않는 게임이라면 '게임 조작 중에만 표시'를 끄세요.
- **안티치트에 걸리나요?**: 게임 프로세스에 접근하지 않지만, 모든 게임이 허용한다고 보장할 수는 없습니다.
- **FPS가 떨어져요**: 화면 전체를 덮는 투명 창이라 게임에 따라 조금 떨어질 수 있습니다. `Ctrl + Alt + O`로 켜고 끄며 비교해 보세요.

## 과학적 근거

게임 속 시야는 도는데 몸은 가만히 있으면 멀미가 생기기 쉽습니다. 이때 주변 시야에 현실과 함께 고정된 기준(rest frame)이 보이면 불편함이 줄어든다는 연구들이 있습니다. 그래서 점은 화면을 따라 움직이지 않고 제자리에 있습니다.

| 설계 | 근거 |
|------|------|
| 주변부에 고정 기준틀을 두고, 움직임에 따라 농도 조절 | 기준틀이 있을 때 불편함으로 멈추기 전까지 더 오래 이동함. 고정 농도와 움직임 연동 농도 모두 해당 (n=44) [1] |
| 주변 시야 자극 줄이기 | 97개 연구 메타분석에서 주변 시야 제한과 독립적 시각 배경이 멀미 감소와 일관되게 연관 [2] |
| 막지 않고 점으로 채우기 | 주변부를 완전히 가릴 때보다 물체를 더 빨리 찾음 (n=20, 멀미는 측정하지 않음) [3] |
| 점의 기본값 (아래 표) | 같은 연구진이 멀미 완화용으로 쓴 값. 점을 본 9명 중 3명만 점을 알아챔. **단, 2분짜리 예비 실험(n=18)이라 멀미 감소는 통계적으로 확인되지 않음** [12] |
| 수평선 모드 | 고정된 수평선만 멀미를 유의하게 줄였고 고정 십자는 효과가 없었음 (n=22, 효과는 크지 않음) [4] |
| 비네트 모드 | 회전·이동 중 시야를 좁히는 방식. VR 게임에서 멀미 감소 (n=201) [5][6] |
| 모드는 한 번에 하나만 | 완화 기법 두 가지를 함께 쓰면 효과가 더해지지 않았고, 일부 경우 효과가 사라짐 [5] |
| 중앙 조준점 (선택) | 고정점 응시가 멀미를 줄임 [7][8], VR FPS의 조준점도 같은 결과 [9]. 단 [4]에서는 효과 없음 |

### 기본값의 출처

| 설정 | 점 [12] | 비네트 [3][6] | 수평선 [4] |
|------|------|------|------|
| 비우는 중앙 → 최대 농도 지점 | 36° → 80° | 36° → 80° | 36° 바깥 (논문은 끊김 없는 선) |
| 평소 농도 → 회전 시 농도 | 0% → 100% | 움직임에 따라 나타남 (여기서는 0% → 100%) | 항상 표시 |
| 점 크기 / 밀도 / 색 | 1.5° / 50% / 검정 | – | – |

### 한계

- **이 프로그램 자체는 임상 검증을 받지 않았습니다.** 검증된 원리를 적용한 것이며, 위 연구는 대부분 일반 모니터가 아니라 VR 헤드셋이나 회전 드럼에서 진행됐습니다.
- 기준틀이 효과가 없었다는 연구도 있습니다 [10][11]. 개인차가 크므로 켠 날과 끈 날을 직접 비교해 보세요.
- 얼마나 빨리 돌려야 나타나는지, 짧은 플릭을 무시하는 기준, 나타나고 사라지는 속도는 논문의 수치가 아니라 이 프로그램이 정한 값입니다.
- 논문의 80°는 VR 헤드셋 기준입니다. 모니터는 그보다 좁아서 화면 끝에서도 점이 최대 농도에 이르지 않습니다.
- 마우스 회전에만 반응합니다. 키보드 이동과 게임패드는 감지하지 않습니다.

## 개발

[Rust](https://rustup.rs)가 필요합니다.

```powershell
git clone https://github.com/aksmfosef11/motion-overlay
cd motion-overlay
cargo build --release   # target\release\motion-overlay.exe
cargo test
```

Rust와 순수 Win32 API(winapi 크레이트)로 작성했습니다. 설정은 `%APPDATA%\motion-overlay`에 JSON으로 저장됩니다.

## 참고 문헌

1. Cao, Jerald & Kopper (2018). Visually-Induced Motion Sickness Reduction via Static and Dynamic Rest Frames. *IEEE VR*. [doi](https://doi.org/10.1109/vr.2018.8446210)
2. Allison & Palmisano (2025). Visual Factors in Cybersickness: A Literature Survey and Meta-Analysis. *Multisensory Research*. [doi](https://doi.org/10.1163/22134808-bja10181)
3. Cao, Grandi & Kopper (2021). Granulated Rest Frames Outperform Field of View Restrictors on Visual Search Performance. *Frontiers in Virtual Reality*. [doi](https://doi.org/10.3389/frvir.2021.604889)
4. Hemmerich, Keshavarz & Hecht (2020). Visually Induced Motion Sickness on the Horizon. *Frontiers in Virtual Reality*. [doi](https://doi.org/10.3389/frvir.2020.582095)
5. Kelly, Doty, Gilbert & Dorneich (2025). Field of View Restriction and Snap Turning as Cybersickness Mitigation Tools. *IEEE TVCG*. [doi](https://doi.org/10.1109/tvcg.2024.3470214)
6. Fernandes & Feiner (2016). Combating VR sickness through subtle dynamic field-of-view modification. *IEEE 3DUI*. [doi](https://doi.org/10.1109/3DUI.2016.7460053)
7. Stern et al. (1990). The effects of fixation and restricted visual field on vection-induced motion sickness. *Aviation, Space, and Environmental Medicine*.
8. Webb & Griffin (2002). Optokinetic stimuli: motion sickness, visual acuity, and eye movements. *Aviation, Space, and Environmental Medicine*.
9. Seok, Kim, Son & Kim (2021). Using Visual Guides to Reduce Virtual Reality Sickness in First-Person Shooter Games. *JMIR Serious Games*. [doi](https://doi.org/10.2196/18020)
10. (2018) The effects of habituation and adding a rest-frame on experienced simulator sickness in an advanced mobility scooter driving simulator. *Ergonomics*. [doi](https://doi.org/10.1080/00140139.2018.1518543)
11. Yip, Ng, Lau & Saunders (2024). Preregistered test of whether a virtual nose reduces cybersickness. *Cognitive Research*. [doi](https://doi.org/10.1186/s41235-024-00593-3)
12. Cao & Kopper (2023). Real-Time Viewport-Aware Optical Flow Estimation in 360-degree Videos for Visually-Induced Motion Sickness Mitigation. *SVR '23*. [arXiv](https://arxiv.org/abs/2301.07669)
13. Draper, Viirre, Furness & Gawron (2001). Effects of image scale and system time delay on simulator sickness within head-coupled virtual environments. *Human Factors*. [doi](https://doi.org/10.1518/001872001775992552)

## 라이선스

[MIT License](LICENSE)
