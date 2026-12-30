# Lucki Charms trainer edition • Series S and X replays

Two community measurements, December 30, 2026. The branch base is for hosting results only. The tested binary is identified below. This is not a beta.3 audit or a certified cold/warm pair.

## Series S

The F4 trainer replayed the recorded vehicle path once (17,115 samples, 27,360 m, 528.082 seconds). Replay sets vehicle position, rotation and velocity. Traffic, camera and scene load can vary. The existing profile and caches were retained.

Ryzen 7 5800X, Radeon RX 7800 XT, driver 32.0.32031.5009. Series S, 1920×1080 output on a 2560×1440 desktop, engine scaling 0.667 per axis. Requested hardware RT, 60 FPS cap and frame generation off. PresentMon recorded DXGI SyncInterval 0 despite a requested setting of 1. The saved profile included quality overrides. This measures presents, without independent displayed-frame or GPU workload certification.

| PresentMon 2.6.1 | Result |
| --- | ---: |
| Present intervals | 25,341 |
| Average FPS | 47.99 |
| Lowest rolling five-second FPS | 33.6 |
| p99 frame time | 33.73 ms |
| Longest frame | 81.64 ms |
| Over 33⅓ ms | 300 (1.18%) |
| Over 50 / 100 ms | 3 / 0 |

[Frame intervals](series-s.csv) contain only timings. The capture brackets both trainer markers. Estimated start 14.3485 seconds into the trace using last CSV write time as the final present and the logged replay end 16.1358 seconds earlier. Bounds are approximate because flushing takes time. Moving the start across 13.344–15 seconds gave 47.98–47.99 FPS. Average is 1000 divided by mean interval. p99 uses nearest rank. Five-second windows begin at recorded presents and count presents in the half-open interval.

## Series X

The same automated vehicle replay completed one loop in 528.087 seconds. All four file hashes below matched Series S. Same PC, same driver, existing caches. The engine reported 3840×2160 output on a 2560×1440 desktop and 0.667 scaling per axis. Hardware RT requested, FG off requested. PresentMon recorded SyncInterval 0 here too.

| PresentMon 2.6.1 | Result |
| --- | ---: |
| Present intervals | 15,880 |
| Average FPS | 30.07 |
| Lowest rolling five-second FPS | 24.4 |
| p99 frame time | 48.64 ms |
| Longest frame | 79.41 ms |
| Over 33⅓ ms | 6,979 (43.95%) |
| Over 50 / 100 ms | 121 / 0 |

[Series X intervals](series-x.csv) use the same timing method, with an estimated start 9.883 seconds into the trace. Shifting the window by ±0.5 seconds kept the average at 30.07 FPS. The mean reached 30 FPS but the drive did not sustain it. Differences in resolution, scene load and settings prevent attributing the gap to a single feature.

## SHA-256 of measured files

- Launcher BE61DF8CB27B2751DF600C82FC5F015070C108C7512ACEE46CE760F22A095D95
- Renderer DLL 1F6E74F0EEEDEAD450365799F9E4F96D0DAAC5FDAB26CFCD3F83CE62AF474616
- Locally generated child AD504BF0290C5C02191BFF5F6CF1D850A30AFAC100E43B215CE8106FE422C006
- Route DA9553F1D9FC525AE0688766C32CC93BA8492FA25BA5BF7207ABF1B4A14A89F0
