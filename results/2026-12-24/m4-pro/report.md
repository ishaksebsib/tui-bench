# tui-bench results (full)

- **Machine:** Apple M4 Pro (Mac16,7), 14 cores, 48 GB
- **System:** macOS 27.2.1, rustc 1.100.1 (20ddd0171 2026-11-25)
- **Spec:** draft 1.0, commit 97803c9, seed 2026
- **Build:** opt-level 3, fat LTO, 1 codegen unit, default CPU, system allocator, default features, Cargo.lock 2624df43a4e3
- **OpenTUI's native code** is the official prebuilt release, not compiled here: version 0.9.19, libopentui.a git hash 6c91dbc7e5fc

Lower is better everywhere. Brackets hold the 95% confidence interval. `raw-ansi` is a hand-written baseline, not a contestant.

Latency and CPU time depend on the clock speed that the system chose. Under this light load it is often far below the maximum, for every entry. Instructions do not depend on it, but some take longer than others.

## W1 startup at 80×24

Launch, draw the dashboard, react to one key, exit.
OpenTUI draws at most 60 times per second, so it may wait up to 16.7 ms for its next frame slot. macOS then wakes it up to about 8 ms late. Both are part of its numbers here.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| first frame, median (ms) | 6.91 [5.99, 8.14] | 14.5 [13.0, 15.9] | 9.56 [8.33, 10.3] | 1.52 [1.32, 1.78] | ratatui |
| first frame, p95 (ms) | 12.5 [11.7, 13.0] | 26.0 [23.5, 26.5] | 15.8 [14.0, 16.1] | 1.64 [1.51, 1.83] | ratatui |
| input ready, median (ms) | 7.06 [6.10, 8.33] | 38.3 [36.9, 40.0] | 9.88 [8.63, 10.6] | 3.88 [3.56, 4.46] | ratatui |
| input ready, p95 (ms) | 12.7 [11.9, 13.2] | 48.6 [43.7, 49.8] | 16.3 [14.5, 16.5] | 2.98 [2.70, 3.32] | ratatui |
| CPU, launch to exit (ms) | 5.22 [4.63, 6.23] | 13.5 [12.5, 14.9] | 8.02 [7.12, 8.85] | 1.69 [1.49, 1.97] | ratatui |
| peak memory, private (MB) | 1.43 [1.43, 1.43] | 4.33 [4.31, 4.34] | 2.02 [2.02, 2.03] | 2.15 [2.14, 2.15] | ratatui |
| peak memory, resident (MB) | 2.20 [2.20, 2.20] | 11.2 [11.2, 11.3] | 3.10 [3.10, 3.11] | 3.63 [3.62, 3.64] | ratatui |

## W1 startup at 120×40

Launch, draw the dashboard, react to one key, exit.
OpenTUI draws at most 60 times per second, so it may wait up to 16.7 ms for its next frame slot. macOS then wakes it up to about 8 ms late. Both are part of its numbers here.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| first frame, median (ms) | 7.15 [6.57, 7.64] | 14.3 [13.7, 15.2] | 8.92 [8.58, 9.56] | 1.60 [1.48, 1.75] | ratatui |
| first frame, p95 (ms) | 11.8 [10.5, 13.1] | 24.5 [22.8, 25.1] | 15.0 [13.5, 15.6] | 1.63 [1.50, 1.82] | ratatui |
| input ready, median (ms) | 7.51 [6.89, 8.01] | 38.4 [37.6, 39.4] | 9.43 [9.02, 10.1] | 4.08 [3.79, 4.28] | ratatui |
| input ready, p95 (ms) | 12.2 [10.9, 13.5] | 47.9 [45.7, 49.1] | 15.7 [14.1, 16.3] | 3.05 [2.84, 3.34] | ratatui |
| CPU, launch to exit (ms) | 5.49 [5.11, 5.80] | 14.5 [13.6, 15.5] | 7.85 [7.60, 8.15] | 1.85 [1.71, 1.98] | ratatui |
| peak memory, private (MB) | 1.46 [1.46, 1.46] | 5.52 [5.51, 5.54] | 2.31 [2.31, 2.32] | 2.39 [2.38, 2.40] | ratatui |
| peak memory, resident (MB) | 2.23 [2.23, 2.23] | 12.4 [12.4, 12.5] | 3.39 [3.39, 3.40] | 3.67 [3.65, 3.67] | ratatui |

## W1 startup at 200×60

Launch, draw the dashboard, react to one key, exit.
OpenTUI draws at most 60 times per second, so it may wait up to 16.7 ms for its next frame slot. macOS then wakes it up to about 8 ms late. Both are part of its numbers here.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| first frame, median (ms) | 7.23 [6.28, 8.23] | 16.2 [14.3, 17.8] | 9.69 [8.71, 12.2] | 1.67 [1.26, 1.94] | ratatui |
| first frame, p95 (ms) | 13.3 [11.9, 13.7] | 26.8 [25.1, 27.7] | 16.9 [14.9, 17.3] | 1.59 [1.51, 1.81] | ratatui |
| input ready, median (ms) | 8.01 [7.13, 9.30] | 39.9 [38.1, 41.9] | 11.0 [9.92, 13.6] | 3.62 [2.89, 4.12] | ratatui |
| input ready, p95 (ms) | 14.8 [13.2, 15.3] | 49.9 [48.5, 50.9] | 18.6 [16.5, 19.2] | 2.68 [2.57, 3.02] | ratatui |
| CPU, launch to exit (ms) | 5.50 [4.81, 6.38] | 17.1 [15.7, 18.6] | 9.00 [8.07, 11.0] | 1.90 [1.50, 2.17] | ratatui |
| peak memory, private (MB) | 1.51 [1.51, 1.51] | 7.08 [7.05, 7.10] | 3.00 [3.00, 3.01] | 2.36 [2.35, 2.37] | ratatui |
| peak memory, resident (MB) | 2.28 [2.28, 2.28] | 14.0 [14.0, 14.0] | 4.08 [4.08, 4.09] | 3.43 [3.43, 3.44] | ratatui |

## W2 idle at 80×24

The dashboard is open and nothing happens.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| CPU while idle (ms) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie |
| output while idle (bytes) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie |
| peak memory, private (MB) | 1.43 [1.43, 1.43] | 4.29 [4.27, 4.42] | 2.02 [1.99, 2.02] | 2.13 [2.12, 2.19] | ratatui |
| peak memory, resident (MB) | 2.20 [2.20, 2.20] | 11.2 [11.2, 11.3] | 3.08 [3.05, 3.08] | 3.64 [3.63, 3.68] | ratatui |

## W2 idle at 120×40

The dashboard is open and nothing happens.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| CPU while idle (ms) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie |
| output while idle (bytes) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie |
| peak memory, private (MB) | 1.46 [1.46, 1.46] | 5.51 [5.46, 5.55] | 2.31 [2.30, 2.33] | 2.39 [2.36, 2.41] | ratatui |
| peak memory, resident (MB) | 2.23 [2.23, 2.23] | 12.4 [12.4, 12.5] | 3.38 [3.37, 3.40] | 3.68 [3.67, 3.70] | ratatui |

## W2 idle at 200×60

The dashboard is open and nothing happens.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| CPU while idle (ms) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie |
| output while idle (bytes) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie |
| peak memory, private (MB) | 1.51 [1.51, 1.51] | 7.00 [6.92, 7.15] | 2.97 [2.97, 2.99] | 2.36 [2.33, 2.41] | ratatui |
| peak memory, resident (MB) | 2.28 [2.28, 2.28] | 13.9 [13.8, 14.1] | 4.03 [4.03, 4.06] | 3.46 [3.43, 3.49] | ratatui |

## W3 sparse at 80×24

One number changes on a full dashboard.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.063 [0.062, 0.065] | 0.196 [0.193, 0.198] | 0.437 [0.433, 0.439] | 0.448 [0.441, 0.455] | opentui |
| latency p95 (ms) | 0.086 [0.079, 0.098] | 0.310 [0.303, 0.322] | 0.529 [0.505, 0.543] | 0.586 [0.560, 0.621] | opentui |
| latency p99 (ms) | 0.110 [0.091, 0.119] | 0.457 [0.401, 0.476] | 0.626 [0.618, 0.668] | 0.730 [0.638, 0.767] | opentui |
| CPU per update (µs) | 36.9 [36.4, 39.2] | 184 [183, 188] | 424 [415, 426] | 0.434 [0.431, 0.448] | opentui |
| instructions per update (thousand) | 42.6 [42.4, 43.3] | 313 [311, 315] | 1495 [1494, 1502] | 0.209 [0.208, 0.211] | opentui |
| output per update (bytes) | 36.0 [36.0, 36.0] | 61.1 [61.1, 61.1] | 54.1 [54.1, 54.1] | 1.13 [1.13, 1.13] | ratatui |
| peak memory, private (MB) | 1.47 [1.45, 1.47] | 4.34 [4.34, 4.42] | 2.05 [2.02, 2.07] | 2.12 [2.09, 2.17] | ratatui |
| peak memory, resident (MB) | 2.24 [2.22, 2.24] | 11.3 [11.2, 11.3] | 3.13 [3.10, 3.16] | 3.60 [3.56, 3.64] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W3 sparse at 120×40

One number changes on a full dashboard.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.063 [0.063, 0.064] | 0.257 [0.248, 0.275] | 0.724 [0.722, 0.726] | 0.354 [0.342, 0.381] | opentui |
| latency p95 (ms) | 0.087 [0.083, 0.093] | 0.543 [0.348, 0.636] | 0.805 [0.798, 0.814] | 0.675 [0.440, 0.796] | opentui |
| latency p99 (ms) | 0.124 [0.110, 0.133] | 0.669 [0.485, 0.706] | 0.881 [0.857, 0.918] | 0.759 [0.551, 0.810] | opentui |
| CPU per update (µs) | 37.5 [36.3, 39.1] | 242 [237, 278] | 717 [716, 720] | 0.338 [0.331, 0.389] | opentui |
| instructions per update (thousand) | 42.6 [42.3, 42.8] | 435 [434, 437] | 2797 [2796, 2799] | 0.156 [0.155, 0.156] | opentui |
| output per update (bytes) | 36.0 [36.0, 36.0] | 61.1 [61.1, 61.1] | 54.1 [54.1, 54.1] | 1.13 [1.13, 1.13] | ratatui |
| peak memory, private (MB) | 1.49 [1.48, 1.49] | 5.54 [5.48, 5.66] | 2.34 [2.32, 2.34] | 2.36 [2.34, 2.43] | ratatui |
| peak memory, resident (MB) | 2.26 [2.25, 2.26] | 12.5 [12.4, 12.5] | 3.42 [3.40, 3.42] | 3.64 [3.63, 3.67] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W3 sparse at 200×60

One number changes on a full dashboard.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.063 [0.063, 0.064] | 0.323 [0.321, 0.326] | 1.29 [1.28, 1.30] | 0.251 [0.249, 0.254] | opentui |
| latency p95 (ms) | 0.085 [0.081, 0.090] | 0.481 [0.450, 0.560] | 1.39 [1.37, 1.41] | 0.346 [0.323, 0.404] | opentui |
| latency p99 (ms) | 0.120 [0.096, 0.140] | 0.628 [0.497, 0.730] | 1.50 [1.43, 1.56] | 0.418 [0.327, 0.497] | opentui |
| CPU per update (µs) | 37.2 [35.4, 37.5] | 314 [310, 337] | 1303 [1283, 1314] | 0.241 [0.237, 0.258] | opentui |
| instructions per update (thousand) | 41.9 [41.7, 42.8] | 591 [589, 593] | 5451 [5446, 5458] | 0.108 [0.108, 0.109] | opentui |
| output per update (bytes) | 36.0 [36.0, 36.0] | 61.1 [61.1, 61.1] | 54.1 [54.1, 54.1] | 1.13 [1.13, 1.13] | ratatui |
| peak memory, private (MB) | 1.52 [1.50, 1.55] | 7.09 [7.02, 7.30] | 3.03 [2.98, 3.06] | 2.34 [2.31, 2.41] | ratatui |
| peak memory, resident (MB) | 2.29 [2.27, 2.32] | 14.0 [14.0, 14.2] | 4.11 [4.06, 4.14] | 3.41 [3.38, 3.46] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.04, ratatui 1.03.

## W4 full at 80×24

Every character and colour changes.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.437 [0.432, 0.443] | 0.709 [0.705, 0.711] | 0.820 [0.816, 0.824] | 0.864 [0.858, 0.869] | opentui |
| latency p95 (ms) | 0.486 [0.472, 0.491] | 0.805 [0.794, 0.820] | 0.893 [0.874, 0.907] | 0.902 [0.883, 0.929] | opentui |
| latency p99 (ms) | 0.545 [0.505, 0.562] | 0.890 [0.868, 0.894] | 0.985 [0.935, 1.06] | 0.903 [0.830, 0.955] | opentui |
| CPU per update (µs) | 306 [303, 321] | 684 [682, 690] | 798 [779, 805] | 0.858 [0.850, 0.879] | opentui |
| instructions per update (thousand) | 970 [967, 972] | 2267 [2262, 2271] | 3151 [3150, 3157] | 0.719 [0.717, 0.721] | opentui |
| output per update (bytes) | 10768 [10768, 10768] | 18878 [18878, 18878] | 12158 [12158, 12158] | 1.55 [1.55, 1.55] | ratatui |
| peak memory, private (MB) | 1.56 [1.56, 1.58] | 3.36 [3.31, 3.41] | 1.57 [1.57, 1.57] | 2.14 [2.10, 2.17] | ratatui |
| peak memory, resident (MB) | 2.33 [2.33, 2.35] | 10.0 [9.96, 10.0] | 2.54 [2.54, 2.54] | 3.94 [3.92, 3.95] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.02.

## W4 full at 120×40

Every character and colour changes.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.958 [0.956, 0.960] | 1.65 [1.65, 1.66] | 1.90 [1.90, 1.91] | 0.868 [0.865, 0.871] | opentui |
| latency p95 (ms) | 1.01 [0.998, 1.02] | 1.78 [1.77, 1.80] | 2.00 [1.99, 2.02] | 0.889 [0.881, 0.898] | opentui |
| latency p99 (ms) | 1.10 [1.05, 1.14] | 1.97 [1.89, 2.03] | 2.15 [2.12, 2.18] | 0.915 [0.879, 0.949] | opentui |
| CPU per update (µs) | 650 [647, 653] | 1609 [1605, 1613] | 1888 [1881, 1896] | 0.852 [0.849, 0.856] | opentui |
| instructions per update (thousand) | 2207 [2204, 2211] | 5648 [5631, 5654] | 7838 [7835, 7841] | 0.721 [0.718, 0.722] | opentui |
| output per update (bytes) | 27877 [27877, 27877] | 47676 [47676, 47676] | 31496 [31496, 31496] | 1.51 [1.51, 1.51] | ratatui |
| peak memory, private (MB) | 1.62 [1.60, 1.62] | 3.80 [3.78, 3.90] | 1.87 [1.87, 1.87] | 2.03 [2.02, 2.09] | ratatui |
| peak memory, resident (MB) | 2.39 [2.37, 2.39] | 10.5 [10.4, 10.5] | 2.83 [2.83, 2.83] | 3.69 [3.68, 3.72] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.02, ratatui 1.02.

## W4 full at 200×60

Every character and colour changes.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 2.22 [2.20, 2.24] | 4.02 [3.99, 4.03] | 4.52 [4.50, 4.53] | 0.889 [0.884, 0.894] | opentui |
| latency p95 (ms) | 2.28 [2.26, 2.30] | 4.24 [4.22, 4.30] | 4.73 [4.68, 4.77] | 0.897 [0.887, 0.912] | opentui |
| latency p99 (ms) | 2.35 [2.33, 2.37] | 4.48 [4.46, 4.65] | 5.24 [4.70, 5.75] | 0.855 [0.778, 0.958] | opentui |
| CPU per update (µs) | 1507 [1497, 1544] | 3922 [3877, 3959] | 4507 [4445, 4551] | 0.870 [0.853, 0.883] | opentui |
| instructions per update (thousand) | 5318 [5315, 5323] | 14122 [14063, 14189] | 19096 [19092, 19127] | 0.740 [0.736, 0.743] | opentui |
| output per update (bytes) | 68296 [68296, 68296] | 120656 [120656, 120656] | 77138 [77138, 77138] | 1.56 [1.56, 1.56] | ratatui |
| peak memory, private (MB) | 1.75 [1.73, 1.75] | 4.60 [4.53, 4.94] | 2.56 [2.56, 2.56] | 1.80 [1.77, 1.93] | ratatui |
| peak memory, resident (MB) | 2.51 [2.48, 2.51] | 11.2 [11.2, 11.6] | 3.52 [3.52, 3.52] | 3.19 [3.18, 3.29] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.02.

## W5 list at 80×24

Scroll through 10,000 items.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.101 [0.100, 0.101] | 0.301 [0.299, 0.302] | 0.450 [0.449, 0.452] | 0.668 [0.664, 0.671] | opentui |
| latency p95 (ms) | 0.135 [0.126, 0.150] | 0.367 [0.360, 0.389] | 0.514 [0.508, 0.518] | 0.715 [0.700, 0.760] | opentui |
| latency p99 (ms) | 0.171 [0.151, 0.326] | 0.466 [0.408, 0.476] | 0.605 [0.574, 0.644] | 0.769 [0.660, 0.826] | opentui |
| CPU per update (µs) | 62.7 [60.0, 62.9] | 285 [282, 295] | 419 [419, 422] | 0.680 [0.673, 0.705] | opentui |
| instructions per update (thousand) | 84.1 [82.4, 84.7] | 790 [786, 794] | 1549 [1545, 1551] | 0.510 [0.507, 0.513] | opentui |
| output per update (bytes) | 1378 [1378, 1378] | 2980 [2980, 2980] | 1689 [1689, 1689] | 1.76 [1.76, 1.76] | ratatui |
| peak memory, private (MB) | 2.64 [2.61, 2.69] | 4.47 [4.34, 4.65] | 6.46 [6.40, 6.48] | 0.693 [0.673, 0.721] | opentui |
| peak memory, resident (MB) | 3.41 [3.38, 3.46] | 11.3 [11.2, 11.4] | 7.52 [7.47, 7.55] | 1.50 [1.48, 1.52] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.04, ratatui 1.02.

## W5 list at 120×40

Scroll through 10,000 items.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.127 [0.127, 0.128] | 0.485 [0.483, 0.487] | 0.731 [0.730, 0.732] | 0.664 [0.661, 0.666] | opentui |
| latency p95 (ms) | 0.160 [0.156, 0.164] | 0.570 [0.555, 0.586] | 0.797 [0.791, 0.808] | 0.715 [0.695, 0.736] | opentui |
| latency p99 (ms) | 0.202 [0.194, 0.210] | 0.677 [0.641, 0.693] | 0.879 [0.852, 0.911] | 0.770 [0.725, 0.804] | opentui |
| CPU per update (µs) | 76.9 [76.3, 77.5] | 469 [466, 471] | 708 [702, 711] | 0.662 [0.657, 0.670] | opentui |
| instructions per update (thousand) | 114 [114, 114] | 1397 [1395, 1399] | 2884 [2882, 2886] | 0.484 [0.484, 0.485] | opentui |
| output per update (bytes) | 2276 [2276, 2276] | 4914 [4914, 4914] | 2800 [2800, 2800] | 1.76 [1.76, 1.76] | ratatui |
| peak memory, private (MB) | 2.67 [2.63, 2.70] | 4.76 [4.71, 4.77] | 6.77 [6.75, 6.77] | 0.703 [0.696, 0.706] | opentui |
| peak memory, resident (MB) | 3.44 [3.40, 3.47] | 11.6 [11.5, 11.6] | 7.83 [7.81, 7.83] | 1.48 [1.47, 1.48] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W5 list at 200×60

Scroll through 10,000 items.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.151 [0.148, 0.153] | 0.802 [0.795, 0.816] | 1.26 [1.26, 1.26] | 0.635 [0.629, 0.646] | opentui |
| latency p95 (ms) | 0.185 [0.173, 0.201] | 0.970 [0.849, 1.09] | 1.35 [1.33, 1.36] | 0.720 [0.634, 0.815] | opentui |
| latency p99 (ms) | 0.223 [0.192, 0.261] | 1.12 [0.909, 1.18] | 1.45 [1.40, 1.51] | 0.776 [0.626, 0.822] | opentui |
| CPU per update (µs) | 90.1 [87.3, 94.4] | 785 [779, 841] | 1263 [1245, 1273] | 0.622 [0.617, 0.666] | opentui |
| instructions per update (thousand) | 148 [148, 150] | 2421 [2414, 2441] | 5514 [5507, 5516] | 0.439 [0.438, 0.443] | opentui |
| output per update (bytes) | 3398 [3398, 3398] | 7327 [7327, 7327] | 4185 [4185, 4185] | 1.75 [1.75, 1.75] | ratatui |
| peak memory, private (MB) | 2.67 [2.62, 2.77] | 5.11 [4.96, 5.16] | 7.46 [7.38, 7.46] | 0.686 [0.665, 0.698] | opentui |
| peak memory, resident (MB) | 3.44 [3.39, 3.54] | 11.9 [11.8, 12.0] | 8.52 [8.44, 8.52] | 1.40 [1.38, 1.42] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.02, ratatui 1.03.

## W5 list-short at 120×40

Scroll through 100 items.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.128 [0.127, 0.128] | 0.484 [0.483, 0.486] | 0.722 [0.720, 0.724] | 0.671 [0.668, 0.674] | opentui |
| latency p95 (ms) | 0.165 [0.160, 0.171] | 0.560 [0.553, 0.569] | 0.789 [0.782, 0.794] | 0.710 [0.699, 0.723] | opentui |
| latency p99 (ms) | 0.211 [0.192, 0.263] | 0.654 [0.629, 0.686] | 0.882 [0.850, 0.901] | 0.741 [0.706, 0.791] | opentui |
| CPU per update (µs) | 77.0 [76.2, 77.7] | 467 [466, 472] | 698 [693, 699] | 0.669 [0.667, 0.678] | opentui |
| instructions per update (thousand) | 114 [114, 114] | 1386 [1383, 1388] | 2841 [2839, 2844] | 0.488 [0.487, 0.489] | opentui |
| output per update (bytes) | 2212 [2212, 2212] | 5161 [5161, 5161] | 2751 [2751, 2751] | 1.88 [1.88, 1.88] | ratatui |
| peak memory, private (MB) | 1.87 [1.86, 1.88] | 3.69 [3.66, 3.72] | 2.08 [2.05, 2.10] | 1.77 [1.75, 1.80] | ratatui |
| peak memory, resident (MB) | 2.64 [2.63, 2.65] | 10.5 [10.5, 10.5] | 3.15 [3.12, 3.17] | 3.34 [3.31, 3.37] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W5 list-huge at 120×40

Scroll through 100,000 items.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.128 [0.127, 0.130] | 0.488 [0.485, 0.495] | 0.729 [0.726, 0.733] | 0.670 [0.663, 0.679] | opentui |
| latency p95 (ms) | 0.167 [0.151, 0.188] | 0.595 [0.556, 0.676] | 0.808 [0.787, 0.847] | 0.736 [0.672, 0.839] | opentui |
| latency p99 (ms) | 0.231 [0.195, 0.309] | 0.747 [0.627, 0.978] | 0.894 [0.864, 0.943] | 0.836 [0.683, 1.12] | tie |
| CPU per update (µs) | 76.8 [75.5, 78.1] | 469 [465, 474] | 703 [700, 712] | 0.667 [0.657, 0.675] | opentui |
| instructions per update (thousand) | 114 [113, 114] | 1390 [1389, 1393] | 2875 [2874, 2876] | 0.483 [0.483, 0.484] | opentui |
| output per update (bytes) | 2276 [2276, 2276] | 4914 [4914, 4914] | 2800 [2800, 2800] | 1.76 [1.76, 1.76] | ratatui |
| peak memory, private (MB) | 9.63 [9.57, 9.66] | 13.8 [13.8, 13.9] | 49.3 [49.3, 49.3] | 0.280 [0.280, 0.282] | opentui |
| peak memory, resident (MB) | 10.4 [10.3, 10.4] | 20.6 [20.6, 20.7] | 50.4 [50.3, 50.4] | 0.409 [0.409, 0.411] | opentui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W5 list-unicode at 120×40

Scroll through 10,000 items with wide characters and emoji.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.128 [0.127, 0.128] | 0.611 [0.607, 0.614] | 0.731 [0.729, 0.734] | 0.835 [0.830, 0.840] | opentui |
| latency p95 (ms) | 0.165 [0.159, 0.172] | 0.719 [0.683, 0.843] | 0.814 [0.800, 0.831] | 0.883 [0.834, 1.05] | tie |
| latency p99 (ms) | 0.205 [0.191, 0.210] | 0.874 [0.754, 0.929] | 0.915 [0.871, 0.940] | 0.956 [0.821, 1.03] | tie |
| CPU per update (µs) | 77.0 [76.2, 77.9] | 594 [589, 599] | 709 [705, 713] | 0.838 [0.830, 0.846] | opentui |
| instructions per update (thousand) | 112 [112, 113] | 1919 [1917, 1923] | 2798 [2796, 2800] | 0.686 [0.685, 0.687] | opentui |
| output per update (bytes) | 2176 [2176, 2176] | 5531 [5531, 5531] | 2931 [2931, 2931] | 1.89 [1.89, 1.89] | ratatui |
| peak memory, private (MB) | 2.65 [2.59, 2.68] | 4.69 [4.63, 4.75] | 6.75 [6.69, 6.76] | 0.694 [0.685, 0.705] | opentui |
| peak memory, resident (MB) | 3.42 [3.36, 3.45] | 11.6 [11.5, 11.6] | 7.82 [7.76, 7.83] | 1.48 [1.47, 1.49] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W5 list-burst at 80×24

2,000 key presses arrive at once in the list.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| time until the final screen (ms) | 0.707 [0.679, 0.717] | 26.0 [19.6, 26.1] | 1.78 [1.76, 1.86] | 14.6 [11.0, 14.8] | ratatui |
| CPU per key (µs) | 0.128 [0.122, 0.136] | 1.27 [1.22, 1.30] | 0.743 [0.734, 0.766] | 1.71 [1.63, 1.75] | ratatui |
| instructions per key (thousand) | 0.150 [0.149, 0.152] | 3.95 [3.86, 3.99] | 2.16 [2.16, 2.26] | 1.83 [1.75, 1.84] | ratatui |
| output per key (bytes) | 1.42 [1.42, 1.42] | 3.64 [3.64, 3.64] | 0.892 [0.892, 0.892] | 4.08 [4.08, 4.08] | ratatui |
| peak memory, private (MB) | 2.29 [2.22, 2.32] | 4.36 [4.31, 4.41] | 6.52 [6.52, 6.55] | 0.668 [0.660, 0.676] | opentui |
| peak memory, resident (MB) | 3.06 [2.99, 3.09] | 11.2 [11.1, 11.2] | 7.59 [7.59, 7.61] | 1.47 [1.47, 1.48] | ratatui |

Median clock speed in GHz: raw-ansi 1.01, opentui 1.02, ratatui 1.02.

## W5 list-burst at 120×40

2,000 key presses arrive at once in the list.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| time until the final screen (ms) | 0.754 [0.738, 0.762] | 24.1 [20.2, 26.5] | 2.05 [2.04, 2.08] | 11.7 [9.81, 13.0] | ratatui |
| CPU per key (µs) | 0.147 [0.143, 0.150] | 1.45 [1.42, 1.47] | 0.887 [0.882, 0.900] | 1.64 [1.59, 1.66] | ratatui |
| instructions per key (thousand) | 0.181 [0.180, 0.184] | 4.60 [4.54, 4.62] | 2.85 [2.84, 2.85] | 1.62 [1.60, 1.62] | ratatui |
| output per key (bytes) | 2.31 [2.31, 2.31] | 5.96 [5.96, 5.96] | 1.50 [1.50, 1.50] | 3.99 [3.99, 3.99] | ratatui |
| peak memory, private (MB) | 2.31 [2.29, 2.32] | 4.62 [4.58, 4.68] | 6.80 [6.77, 6.82] | 0.680 [0.673, 0.688] | opentui |
| peak memory, resident (MB) | 3.08 [3.06, 3.09] | 11.4 [11.4, 11.5] | 7.86 [7.83, 7.88] | 1.45 [1.45, 1.46] | ratatui |

Median clock speed in GHz: raw-ansi 1.01, opentui 1.02, ratatui 1.02.

## W5 list-burst at 200×60

2,000 key presses arrive at once in the list.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| time until the final screen (ms) | 0.797 [0.776, 0.815] | 23.5 [19.1, 27.8] | 2.63 [2.54, 2.70] | 8.95 [7.33, 10.8] | ratatui |
| CPU per key (µs) | 0.149 [0.144, 0.160] | 1.80 [1.75, 1.81] | 1.19 [1.15, 1.22] | 1.51 [1.46, 1.57] | ratatui |
| instructions per key (thousand) | 0.215 [0.209, 0.216] | 5.63 [5.62, 5.66] | 4.24 [4.24, 4.25] | 1.33 [1.32, 1.33] | ratatui |
| output per key (bytes) | 3.40 [3.40, 3.40] | 9.23 [9.23, 9.23] | 2.53 [2.53, 2.53] | 3.64 [3.64, 3.64] | ratatui |
| peak memory, private (MB) | 2.29 [2.29, 2.29] | 4.95 [4.92, 5.08] | 7.50 [7.43, 7.50] | 0.659 [0.656, 0.677] | opentui |
| peak memory, resident (MB) | 3.06 [3.06, 3.06] | 11.8 [11.7, 11.9] | 8.57 [8.49, 8.57] | 1.37 [1.37, 1.39] | ratatui |

Median clock speed in GHz: raw-ansi 1.01, opentui 1.02, ratatui 1.02.

## W6 stream at 80×24

Words are appended to wrapped text that follows its end.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.105 [0.104, 0.106] | 0.246 [0.243, 0.248] | 0.363 [0.359, 0.367] | 0.677 [0.666, 0.685] | opentui |
| latency p95 (ms) | 0.125 [0.123, 0.129] | 0.455 [0.424, 0.481] | 0.580 [0.578, 0.583] | 0.783 [0.732, 0.827] | opentui |
| latency p99 (ms) | 0.150 [0.138, 0.165] | 0.542 [0.528, 0.545] | 0.622 [0.600, 0.639] | 0.872 [0.839, 0.908] | opentui |
| CPU per update (µs) | 66.6 [65.0, 68.5] | 252 [245, 253] | 346 [340, 350] | 0.728 [0.704, 0.742] | opentui |
| instructions per update (thousand) | 103 [102, 103] | 631 [630, 636] | 1245 [1243, 1249] | 0.506 [0.505, 0.510] | opentui |
| output per update (bytes) | 1950 [1950, 1950] | 447 [447, 447] | 273 [273, 273] | 1.64 [1.64, 1.64] | ratatui |
| peak memory, private (MB) | 1.80 [1.78, 1.83] | 4.60 [4.53, 4.66] | 2.00 [1.97, 2.03] | 2.30 [2.25, 2.36] | ratatui |
| peak memory, resident (MB) | 2.57 [2.55, 2.60] | 11.6 [11.5, 11.7] | 3.06 [3.04, 3.09] | 3.79 [3.74, 3.83] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W6 stream at 120×40

Words are appended to wrapped text that follows its end.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.161 [0.159, 0.162] | 0.357 [0.356, 0.359] | 0.609 [0.607, 0.612] | 0.586 [0.583, 0.589] | opentui |
| latency p95 (ms) | 0.197 [0.194, 0.202] | 0.717 [0.711, 0.725] | 1.22 [1.21, 1.22] | 0.589 [0.582, 0.597] | opentui |
| latency p99 (ms) | 0.232 [0.219, 0.247] | 0.789 [0.770, 0.801] | 1.27 [1.26, 1.28] | 0.622 [0.607, 0.633] | opentui |
| CPU per update (µs) | 95.4 [94.5, 97.7] | 371 [368, 374] | 625 [619, 629] | 0.593 [0.587, 0.600] | opentui |
| instructions per update (thousand) | 157 [156, 158] | 1101 [1101, 1104] | 2560 [2560, 2564] | 0.430 [0.430, 0.431] | opentui |
| output per update (bytes) | 4092 [4092, 4092] | 676 [676, 676] | 573 [573, 573] | 1.18 [1.18, 1.18] | ratatui |
| peak memory, private (MB) | 2.00 [1.98, 2.02] | 4.84 [4.80, 4.91] | 2.29 [2.27, 2.29] | 2.11 [2.10, 2.14] | ratatui |
| peak memory, resident (MB) | 2.77 [2.75, 2.79] | 11.8 [11.8, 11.9] | 3.36 [3.35, 3.37] | 3.52 [3.51, 3.54] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W6 stream at 200×60

Words are appended to wrapped text that follows its end.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.307 [0.305, 0.310] | 0.738 [0.735, 0.742] | 1.36 [1.35, 1.41] | 0.543 [0.524, 0.549] | opentui |
| latency p95 (ms) | 0.344 [0.333, 0.348] | 0.992 [0.939, 1.02] | 1.53 [1.42, 1.63] | 0.646 [0.597, 0.706] | opentui |
| latency p99 (ms) | 0.386 [0.373, 0.391] | 1.80 [1.79, 1.84] | 2.82 [2.81, 2.92] | 0.637 [0.615, 0.653] | opentui |
| CPU per update (µs) | 165 [160, 169] | 757 [755, 770] | 1393 [1385, 1473] | 0.543 [0.514, 0.553] | opentui |
| instructions per update (thousand) | 322 [322, 325] | 2625 [2621, 2632] | 6324 [6319, 6343] | 0.415 [0.414, 0.416] | opentui |
| output per update (bytes) | 11639 [11639, 11639] | 919 [919, 919] | 618 [618, 618] | 1.49 [1.49, 1.49] | ratatui |
| peak memory, private (MB) | 1.82 [1.79, 1.87] | 5.05 [5.02, 5.23] | 2.98 [2.96, 3.01] | 1.69 [1.67, 1.75] | ratatui |
| peak memory, resident (MB) | 2.59 [2.56, 2.64] | 12.0 [12.0, 12.2] | 4.05 [4.02, 4.07] | 2.98 [2.94, 3.01] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W6 stream-unicode at 120×40

The same with wide characters and emoji.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.170 [0.169, 0.171] | 0.465 [0.461, 0.474] | 0.748 [0.747, 0.750] | 0.622 [0.616, 0.633] | opentui |
| latency p95 (ms) | 0.213 [0.203, 0.227] | 0.933 [0.918, 0.943] | 0.973 [0.919, 1.09] | 0.959 [0.853, 1.01] | tie |
| latency p99 (ms) | 0.259 [0.223, 0.361] | 1.06 [1.03, 1.09] | 1.48 [1.47, 1.50] | 0.717 [0.691, 0.737] | opentui |
| CPU per update (µs) | 101 [101, 102] | 483 [479, 491] | 755 [754, 762] | 0.640 [0.631, 0.651] | opentui |
| instructions per update (thousand) | 170 [170, 170] | 1502 [1500, 1504] | 2971 [2970, 2973] | 0.506 [0.505, 0.506] | opentui |
| output per update (bytes) | 4955 [4955, 4955] | 796 [796, 796] | 523 [523, 523] | 1.52 [1.52, 1.52] | ratatui |
| peak memory, private (MB) | 1.87 [1.85, 1.88] | 4.81 [4.78, 4.88] | 2.29 [2.28, 2.31] | 2.10 [2.08, 2.13] | ratatui |
| peak memory, resident (MB) | 2.64 [2.62, 2.65] | 11.9 [11.9, 12.0] | 3.38 [3.36, 3.39] | 3.53 [3.52, 3.56] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W6 stream-burst at 80×24

2,000 words arrive at once.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| time until the final screen (ms) | 9.47 [8.50, 12.1] | 40.2 [40.1, 48.9] | 2.89 [2.86, 3.18] | 13.9 [12.6, 17.1] | ratatui |
| CPU per key (µs) | 4.65 [4.05, 5.87] | 17.2 [16.2, 22.3] | 1.30 [1.28, 1.37] | 13.2 [12.3, 17.4] | ratatui |
| instructions per key (thousand) | 19.2 [19.1, 21.6] | 104 [103, 104] | 4.14 [4.13, 4.16] | 25.1 [24.9, 25.1] | ratatui |
| output per key (bytes) | 1.87 [1.87, 1.87] | 4.55 [4.55, 4.55] | 1.39 [1.39, 1.39] | 3.27 [3.27, 3.27] | ratatui |
| peak memory, private (MB) | 1.59 [1.56, 1.62] | 8.13 [6.75, 8.98] | 1.93 [1.91, 1.93] | 4.20 [3.51, 4.65] | ratatui |
| peak memory, resident (MB) | 2.36 [2.33, 2.39] | 15.1 [13.7, 16.0] | 3.00 [2.97, 3.00] | 5.04 [4.59, 5.33] | ratatui |

Median clock speed in GHz: raw-ansi 1.10, opentui 1.74, ratatui 1.02. **The speeds differ by 71%**, which affects latency and CPU time.

## W6 stream-burst at 120×40

2,000 words arrive at once.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| time until the final screen (ms) | 7.65 [7.60, 8.25] | 39.5 [38.8, 40.3] | 3.39 [3.35, 3.44] | 11.7 [11.4, 11.9] | ratatui |
| CPU per key (µs) | 3.65 [3.63, 3.94] | 16.8 [16.5, 17.4] | 1.55 [1.54, 1.58] | 10.8 [10.6, 11.3] | ratatui |
| instructions per key (thousand) | 16.7 [16.7, 16.8] | 104 [104, 105] | 5.25 [5.25, 5.29] | 19.9 [19.7, 19.9] | ratatui |
| output per key (bytes) | 4.07 [4.07, 4.07] | 9.89 [9.89, 9.89] | 2.93 [2.93, 2.93] | 3.37 [3.37, 3.37] | ratatui |
| peak memory, private (MB) | 1.57 [1.57, 1.58] | 8.09 [7.18, 8.63] | 2.21 [2.19, 2.23] | 3.66 [3.25, 3.92] | ratatui |
| peak memory, resident (MB) | 2.34 [2.34, 2.35] | 15.1 [14.2, 15.6] | 3.28 [3.26, 3.30] | 4.60 [4.33, 4.78] | ratatui |

Median clock speed in GHz: raw-ansi 1.17, opentui 1.82, ratatui 1.02. **The speeds differ by 78%**, which affects latency and CPU time.

## W6 stream-burst at 200×60

2,000 words arrive at once.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| time until the final screen (ms) | 8.76 [8.47, 9.40] | 40.2 [39.7, 42.3] | 5.01 [4.98, 5.50] | 8.03 [7.29, 8.47] | ratatui |
| CPU per key (µs) | 4.04 [4.01, 4.49] | 17.8 [17.2, 18.9] | 2.38 [2.37, 2.45] | 7.48 [7.22, 7.93] | ratatui |
| instructions per key (thousand) | 16.0 [15.9, 17.1] | 111 [111, 114] | 9.09 [9.08, 9.10] | 12.3 [12.2, 12.6] | ratatui |
| output per key (bytes) | 11.5 [11.5, 11.5] | 28.1 [28.1, 28.1] | 9.24 [9.24, 9.24] | 3.04 [3.04, 3.04] | ratatui |
| peak memory, private (MB) | 1.72 [1.69, 1.72] | 8.90 [6.82, 9.39] | 2.90 [2.87, 2.90] | 3.07 [2.38, 3.24] | ratatui |
| peak memory, resident (MB) | 2.49 [2.46, 2.49] | 15.9 [13.8, 16.4] | 3.96 [3.94, 3.96] | 4.00 [3.50, 4.13] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.86, ratatui 1.02. **The speeds differ by 83%**, which affects latency and CPU time.

## W7 diff at 120×40

Scroll through a coloured code diff.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.196 [0.195, 0.197] | 0.564 [0.562, 0.565] | 0.822 [0.820, 0.824] | 0.685 [0.683, 0.688] | opentui |
| latency p95 (ms) | 0.231 [0.230, 0.235] | 0.659 [0.649, 0.668] | 0.895 [0.888, 0.910] | 0.736 [0.721, 0.750] | opentui |
| latency p99 (ms) | 0.265 [0.258, 0.283] | 0.769 [0.763, 0.782] | 0.975 [0.953, 0.992] | 0.789 [0.773, 0.815] | opentui |
| CPU per update (µs) | 137 [136, 139] | 550 [548, 553] | 812 [809, 815] | 0.678 [0.673, 0.682] | opentui |
| instructions per update (thousand) | 347 [346, 355] | 1620 [1618, 1621] | 3197 [3196, 3202] | 0.507 [0.506, 0.507] | opentui |
| output per update (bytes) | 3996 [3996, 3996] | 8583 [8583, 8583] | 6344 [6344, 6344] | 1.35 [1.35, 1.35] | ratatui |
| peak memory, private (MB) | 2.21 [2.19, 2.22] | 7.77 [7.74, 7.85] | 2.51 [2.49, 2.53] | 3.10 [3.08, 3.14] | ratatui |
| peak memory, resident (MB) | 2.98 [2.96, 2.99] | 14.8 [14.8, 14.9] | 3.56 [3.54, 3.58] | 4.17 [4.14, 4.20] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.02.

## W8 resize-chat at 120×40

The window changes between 120 and 100 columns.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 3.85 [3.81, 3.87] | 4.09 [4.06, 4.12] | 6.53 [6.48, 6.58] | 0.627 [0.619, 0.633] | opentui |
| latency p95 (ms) | 4.07 [4.05, 4.09] | 4.54 [4.39, 4.68] | 6.89 [6.87, 6.91] | 0.659 [0.637, 0.680] | opentui |
| latency p99 (ms) | 4.28 [4.17, 4.31] | 4.93 [4.74, 5.17] | 7.19 [6.97, 7.55] | 0.686 [0.632, 0.732] | opentui |
| CPU per resize (µs) | 3738 [3693, 3750] | 4389 [4358, 4427] | 6471 [6422, 6504] | 0.678 [0.673, 0.686] | opentui |
| instructions per resize (thousand) | 12182 [12167, 12237] | 11491 [11477, 11498] | 20444 [20428, 20459] | 0.562 [0.561, 0.563] | opentui |
| output per resize (bytes) | 3011 [3011, 3011] | 13458 [13458, 13458] | 4865 [4865, 4865] | 2.77 [2.77, 2.77] | ratatui |
| peak memory, private (MB) | 2.89 [2.76, 2.91] | 15.0 [14.9, 15.2] | 3.23 [3.20, 3.35] | 4.65 [4.50, 4.75] | ratatui |
| peak memory, resident (MB) | 3.65 [3.52, 3.67] | 22.1 [22.0, 22.3] | 4.31 [4.28, 4.43] | 5.13 [5.01, 5.20] | ratatui |

Median clock speed in GHz: raw-ansi 1.03, opentui 1.04, ratatui 1.04.

## Failed runs

None of 1200.
