# tui-bench results (noise check)

- **Machine:** Apple M4 Pro (Mac16,7), 14 cores, 48 GB
- **System:** macOS 27.2.1, rustc 1.100.1 (20ddd0171 2026-11-25)
- **Spec:** draft 1.0, commit 5d9bde6, seed 21
- **Build:** opt-level 3, fat LTO, 1 codegen unit, default CPU, system allocator, default features, Cargo.lock 2624df43a4e3
- **OpenTUI's native code** is the official prebuilt release, not compiled here: version 0.9.19, libopentui.a git hash 6c91dbc7e5fc

**This is a trial, not an official result.**

Lower is better everywhere. Brackets hold the 95% confidence interval. `raw-ansi` is a hand-written baseline, not a contestant.

Latency and CPU time depend on the clock speed that the system chose. Under this light load it is often far below the maximum, for every entry. Instructions do not depend on it, but some take longer than others.

## W1 startup at 120×40

Launch, draw the dashboard, react to one key, exit.
OpenTUI draws at most 60 times per second, so it may wait up to 16.7 ms for its next frame slot. macOS then wakes it up to about 8 ms late. Both are part of its numbers here.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| first frame, median (ms) | 17.1 [15.0, 24.8] | 19.7 [15.7, 26.0] | 10.9 [9.13, 15.5] | 11.4 [7.31, 13.3] | 0.867 [0.621, 1.38] | tie | 0.950 [0.701, 1.79] | tie |
| first frame, p95 (ms) | 25.9 [19.6, 27.5] | 26.7 [22.5, 27.3] | 15.9 [12.7, 16.2] | 14.5 [12.4, 15.2] | 0.971 [0.722, 1.16] | tie | 1.10 [0.898, 1.28] | tie |
| input ready, median (ms) | 38.2 [35.4, 46.0] | 39.9 [36.2, 43.7] | 11.5 [9.70, 16.2] | 12.1 [7.59, 14.0] | 0.957 [0.833, 1.20] | tie | 0.952 [0.707, 1.76] | tie |
| input ready, p95 (ms) | 49.4 [39.7, 51.7] | 46.1 [42.0, 47.7] | 16.7 [13.3, 17.1] | 15.2 [13.1, 15.9] | 1.07 [0.850, 1.22] | tie | 1.10 [0.909, 1.28] | tie |
| CPU, launch to exit (ms) | 17.1 [14.8, 23.6] | 19.6 [15.8, 24.5] | 9.61 [8.23, 14.1] | 10.1 [6.57, 11.9] | 0.870 [0.623, 1.32] | tie | 0.949 [0.718, 1.77] | tie |
| peak memory, private (MB) | 5.53 [5.46, 5.55] | 5.52 [5.49, 5.54] | 2.33 [2.31, 2.34] | 2.31 [2.31, 2.31] | 1.00 [0.989, 1.01] | tie | 1.01 [0.998, 1.01] | tie |
| peak memory, resident (MB) | 12.4 [12.4, 12.5] | 12.4 [12.4, 12.4] | 3.41 [3.39, 3.42] | 3.39 [3.39, 3.39] | 1.00 [0.998, 1.00] | tie | 1.00 [0.999, 1.01] | tie |

## W2 idle at 120×40

The dashboard is open and nothing happens.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| CPU while idle (ms) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie | – | tie |
| output while idle (bytes) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie | – | tie |
| peak memory, private (MB) | 5.47 [5.38, 5.65] | 5.52 [5.43, 5.57] | 2.33 [2.28, 2.37] | 2.31 [2.22, 2.35] | 0.991 [0.967, 1.04] | tie | 1.01 [0.970, 1.07] | tie |
| peak memory, resident (MB) | 12.4 [12.3, 12.6] | 12.5 [12.3, 12.5] | 3.39 [3.35, 3.44] | 3.38 [3.29, 3.42] | 0.995 [0.988, 1.02] | tie | 1.00 [0.979, 1.05] | tie |

## W3 sparse at 120×40

One number changes on a full dashboard.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 0.247 [0.231, 0.254] | 0.249 [0.239, 0.264] | 0.724 [0.723, 0.736] | 0.726 [0.707, 0.742] | 0.989 [0.912, 1.06] | tie | 0.998 [0.977, 1.02] | tie |
| latency p95 (ms) | 0.358 [0.342, 0.402] | 0.357 [0.297, 0.434] | 0.797 [0.769, 0.798] | 0.833 [0.712, 0.936] | 1.00 [0.792, 1.28] | tie | 0.958 [0.849, 1.11] | tie |
| latency p99 (ms) | 0.416 [0.296, 0.457] | 0.453 [0.272, 0.464] | 0.844 [0.764, 1.34] | 0.893 [0.722, 0.914] | 0.917 [0.689, 1.41] | tie | 0.945 [0.867, 1.85] | tie |
| CPU per update (µs) | 233 [226, 242] | 241 [214, 246] | 721 [720, 726] | 724 [693, 736] | 0.967 [0.916, 1.13] | tie | 0.995 [0.977, 1.05] | tie |
| instructions per update (thousand) | 435 [432, 439] | 434 [433, 437] | 2805 [2773, 2822] | 2797 [2795, 2815] | 1.00 [0.988, 1.01] | tie | 1.00 [0.985, 1.01] | tie |
| output per update (bytes) | 61.1 [61.1, 61.1] | 61.1 [61.1, 61.1] | 54.1 [54.1, 54.1] | 54.1 [54.1, 54.1] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 5.54 [5.41, 5.58] | 5.55 [5.47, 5.69] | 2.34 [2.30, 2.34] | 2.34 [2.30, 2.39] | 0.997 [0.951, 1.02] | tie | 1.00 [0.963, 1.02] | tie |
| peak memory, resident (MB) | 12.5 [12.3, 12.5] | 12.5 [12.4, 12.6] | 3.42 [3.38, 3.42] | 3.42 [3.38, 3.47] | 1.00 [0.982, 1.01] | tie | 1.00 [0.975, 1.01] | tie |

Median clock speed in GHz: opentui 1.03, opentui-again 1.04, ratatui 1.02, ratatui-again 1.03.

## W4 full at 120×40

Every character and colour changes.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 1.65 [1.63, 1.68] | 1.66 [1.64, 1.68] | 1.90 [1.89, 1.90] | 1.90 [1.87, 2.00] | 0.998 [0.983, 1.02] | tie | 0.999 [0.952, 1.01] | tie |
| latency p95 (ms) | 1.75 [1.69, 1.84] | 1.81 [1.67, 1.83] | 2.06 [1.89, 2.08] | 2.02 [1.85, 2.20] | 0.969 [0.935, 1.05] | tie | 1.02 [0.916, 1.11] | tie |
| latency p99 (ms) | 1.91 [1.53, 2.61] | 2.26 [1.93, 3.22] | 2.32 [1.85, 2.45] | 2.23 [1.71, 2.29] | 0.847 [0.500, 1.24] | tie | 1.04 [0.842, 1.33] | tie |
| CPU per update (µs) | 1610 [1582, 1660] | 1623 [1579, 1640] | 1876 [1838, 1900] | 1889 [1864, 1924] | 0.992 [0.965, 1.05] | tie | 0.993 [0.955, 1.02] | tie |
| instructions per update (thousand) | 5663 [5635, 5682] | 5682 [5623, 5688] | 7841 [7825, 7854] | 7838 [7828, 7855] | 0.997 [0.991, 1.01] | tie | 1.00 [0.996, 1.00] | tie |
| output per update (bytes) | 47676 [47676, 47676] | 47676 [47676, 47676] | 31496 [31496, 31496] | 31496 [31496, 31496] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 3.79 [3.70, 4.18] | 3.80 [3.63, 3.80] | 1.85 [1.85, 1.90] | 1.85 [1.85, 1.90] | 0.996 [0.973, 1.16] | tie | 1.00 [0.977, 1.02] | tie |
| peak memory, resident (MB) | 10.4 [10.3, 10.8] | 10.5 [10.3, 10.5] | 2.82 [2.82, 2.86] | 2.82 [2.82, 2.86] | 0.998 [0.990, 1.05] | tie | 1.00 [0.985, 1.02] | tie |

Median clock speed in GHz: opentui 1.02, opentui-again 1.02, ratatui 1.03, ratatui-again 1.02.

## W5 list at 120×40

Scroll through 10,000 items.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 0.475 [0.470, 0.477] | 0.487 [0.458, 0.559] | 0.718 [0.714, 0.721] | 0.721 [0.713, 0.732] | 0.975 [0.844, 1.03] | tie | 0.996 [0.980, 1.01] | tie |
| latency p95 (ms) | 0.536 [0.481, 0.603] | 0.589 [0.421, 0.715] | 0.771 [0.740, 0.803] | 0.794 [0.715, 0.812] | 0.910 [0.732, 1.28] | tie | 0.971 [0.931, 1.10] | tie |
| latency p99 (ms) | 0.587 [0.518, 0.607] | 0.885 [0, 1.46] | 0.812 [0.771, 0.828] | 0.977 [0.570, 1.39] | 0.663 [0.370, 2.38] | tie | 0.831 [0.547, 1.32] | tie |
| CPU per update (µs) | 456 [453, 457] | 459 [452, 542] | 696 [684, 698] | 698 [692, 702] | 0.994 [0.828, 1.01] | tie | 0.998 [0.975, 1.01] | tie |
| instructions per update (thousand) | 1368 [1356, 1370] | 1368 [1352, 1390] | 2838 [2834, 2847] | 2841 [2835, 2870] | 1.000 [0.975, 1.01] | tie | 0.999 [0.987, 1.00] | tie |
| output per update (bytes) | 4863 [4863, 4863] | 4863 [4863, 4863] | 2739 [2739, 2739] | 2739 [2739, 2739] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 4.57 [4.53, 4.70] | 4.60 [4.56, 4.60] | 6.75 [6.75, 6.79] | 6.72 [6.72, 6.94] | 0.993 [0.983, 1.03] | tie | 1.00 [0.973, 1.01] | tie |
| peak memory, resident (MB) | 11.4 [11.3, 11.5] | 11.4 [11.4, 11.4] | 7.82 [7.82, 7.86] | 7.78 [7.78, 8.00] | 0.999 [0.991, 1.01] | tie | 1.00 [0.976, 1.01] | tie |

Median clock speed in GHz: opentui 1.03, opentui-again 1.04, ratatui 1.02, ratatui-again 1.03.

## W5 list-short at 120×40

Scroll through 100 items.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 0.483 [0.478, 0.486] | 0.480 [0.461, 0.505] | 0.722 [0.710, 0.730] | 0.720 [0.711, 0.735] | 1.01 [0.957, 1.05] | tie | 1.00 [0.982, 1.02] | tie |
| latency p95 (ms) | 0.546 [0.482, 0.584] | 0.576 [0.427, 0.700] | 0.783 [0.762, 0.828] | 0.785 [0.717, 0.840] | 0.949 [0.736, 1.24] | tie | 0.997 [0.907, 1.10] | tie |
| latency p99 (ms) | 0.641 [0.389, 0.657] | 0.671 [0.385, 0.723] | 0.907 [0.749, 0.907] | 0.862 [0.653, 0.929] | 0.955 [0.652, 1.47] | tie | 1.05 [0.879, 1.36] | tie |
| CPU per update (µs) | 471 [438, 472] | 469 [421, 492] | 690 [688, 712] | 693 [691, 708] | 1.00 [0.891, 1.12] | tie | 0.996 [0.972, 1.03] | tie |
| instructions per update (thousand) | 1381 [1376, 1383] | 1383 [1372, 1387] | 2841 [2829, 2843] | 2838 [2836, 2841] | 0.999 [0.992, 1.01] | tie | 1.00 [0.996, 1.00] | tie |
| output per update (bytes) | 5101 [5101, 5101] | 5101 [5101, 5101] | 2754 [2754, 2754] | 2754 [2754, 2754] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 3.62 [3.53, 3.80] | 3.64 [3.46, 3.68] | 2.08 [1.99, 2.08] | 2.06 [2.02, 2.11] | 0.995 [0.960, 1.10] | tie | 1.01 [0.946, 1.03] | tie |
| peak memory, resident (MB) | 10.4 [10.3, 10.6] | 10.5 [10.2, 10.5] | 3.15 [3.06, 3.15] | 3.13 [3.09, 3.17] | 0.997 [0.988, 1.04] | tie | 1.01 [0.964, 1.02] | tie |

Median clock speed in GHz: opentui 1.02, opentui-again 1.03, ratatui 1.04, ratatui-again 1.03.

## W5 list-huge at 120×40

Scroll through 100,000 items.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 0.474 [0.467, 0.477] | 0.477 [0.460, 0.498] | 0.718 [0.711, 0.724] | 0.721 [0.715, 0.727] | 0.994 [0.951, 1.03] | tie | 0.996 [0.987, 1.01] | tie |
| latency p95 (ms) | 0.547 [0.519, 0.566] | 0.598 [0.447, 0.622] | 0.775 [0.760, 0.785] | 0.785 [0.707, 0.822] | 0.915 [0.864, 1.17] | tie | 0.988 [0.931, 1.08] | tie |
| latency p99 (ms) | 0.620 [0.492, 0.620] | 0.665 [0.635, 1.85] | 0.816 [0.771, 0.839] | 0.839 [0.665, 1.06] | 0.932 [0.229, 0.977] | opentui | 0.972 [0.731, 1.21] | tie |
| CPU per update (µs) | 458 [453, 466] | 468 [436, 504] | 691 [681, 697] | 698 [684, 713] | 0.979 [0.898, 1.07] | tie | 0.989 [0.956, 1.02] | tie |
| instructions per update (thousand) | 1362 [1362, 1369] | 1361 [1355, 1367] | 2831 [2826, 2851] | 2830 [2823, 2833] | 1.00 [0.996, 1.01] | tie | 1.00 [0.997, 1.01] | tie |
| output per update (bytes) | 4863 [4863, 4863] | 4863 [4863, 4863] | 2739 [2739, 2739] | 2739 [2739, 2739] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 13.7 [13.6, 14.0] | 13.7 [13.7, 13.8] | 49.3 [49.3, 49.3] | 49.3 [49.3, 49.4] | 0.999 [0.986, 1.02] | tie | 1.00 [0.999, 1.00] | tie |
| peak memory, resident (MB) | 20.5 [20.5, 20.8] | 20.5 [20.5, 20.6] | 50.4 [50.4, 50.4] | 50.4 [50.3, 50.4] | 1.00 [0.994, 1.02] | tie | 1.00 [0.999, 1.00] | tie |

Median clock speed in GHz: opentui 1.03, opentui-again 1.03, ratatui 1.03, ratatui-again 1.02.

## W5 list-unicode at 120×40

Scroll through 10,000 items with wide characters and emoji.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 0.609 [0.605, 0.615] | 0.613 [0.599, 0.639] | 0.730 [0.728, 0.731] | 0.729 [0.725, 0.740] | 0.994 [0.954, 1.02] | tie | 1.00 [0.988, 1.01] | tie |
| latency p95 (ms) | 0.685 [0.634, 0.810] | 0.734 [0.611, 0.852] | 0.812 [0.768, 0.900] | 0.809 [0.723, 0.825] | 0.933 [0.754, 1.21] | tie | 1.00 [0.939, 1.20] | tie |
| latency p99 (ms) | 0.782 [0.567, 0.868] | 0.863 [0.687, 0.949] | 0.877 [0.702, 1.00] | 0.881 [0.804, 0.881] | 0.906 [0.618, 1.20] | tie | 0.995 [0.826, 1.17] | tie |
| CPU per update (µs) | 596 [575, 613] | 604 [584, 615] | 710 [700, 711] | 705 [696, 708] | 0.987 [0.935, 1.05] | tie | 1.01 [0.988, 1.02] | tie |
| instructions per update (thousand) | 1932 [1926, 1946] | 1941 [1932, 1968] | 2792 [2788, 2796] | 2793 [2792, 2797] | 0.996 [0.978, 1.01] | tie | 1.000 [0.997, 1.00] | tie |
| output per update (bytes) | 5395 [5395, 5395] | 5395 [5395, 5395] | 2883 [2883, 2883] | 2883 [2883, 2883] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 4.57 [4.57, 4.66] | 4.62 [4.58, 4.62] | 6.73 [6.73, 6.73] | 6.73 [6.73, 7.00] | 0.989 [0.989, 1.02] | tie | 1.00 [0.962, 1.00] | tie |
| peak memory, resident (MB) | 11.4 [11.4, 11.5] | 11.5 [11.4, 11.5] | 7.80 [7.80, 7.80] | 7.80 [7.80, 8.06] | 0.997 [0.990, 1.01] | tie | 1.00 [0.967, 1.00] | tie |

Median clock speed in GHz: opentui 1.02, opentui-again 1.03, ratatui 1.02, ratatui-again 1.03.

## W5 list-burst at 120×40

2,000 key presses arrive at once in the list.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| time until the final screen (ms) | 22.2 [19.4, 22.4] | 22.2 [22.1, 29.1] | 2.07 [2.02, 2.09] | 2.06 [2.02, 2.07] | 1.00 [0.655, 1.01] | tie | 1.01 [0.975, 1.03] | tie |
| CPU per key (µs) | 1.46 [1.46, 1.52] | 1.42 [0.985, 1.55] | 0.892 [0.885, 0.900] | 0.883 [0.871, 0.908] | 1.03 [0.938, 1.48] | tie | 1.01 [0.975, 1.03] | tie |
| instructions per key (thousand) | 4.63 [4.46, 4.84] | 4.57 [4.54, 5.00] | 2.84 [2.84, 2.85] | 2.84 [2.84, 2.85] | 1.01 [0.890, 1.07] | tie | 1.000 [0.996, 1.00] | tie |
| output per key (bytes) | 5.96 [5.96, 5.96] | 5.96 [5.96, 5.96] | 1.50 [1.50, 1.50] | 1.50 [1.50, 1.50] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 4.64 [4.55, 4.68] | 4.62 [4.44, 4.75] | 6.82 [6.68, 6.82] | 6.82 [6.68, 6.82] | 1.00 [0.957, 1.05] | tie | 1.00 [0.981, 1.02] | tie |
| peak memory, resident (MB) | 11.5 [11.4, 11.5] | 11.4 [11.3, 11.6] | 7.88 [7.75, 7.88] | 7.88 [7.75, 7.88] | 1.00 [0.976, 1.02] | tie | 1.00 [0.983, 1.02] | tie |

Median clock speed in GHz: opentui 1.02, opentui-again 1.02, ratatui 1.02, ratatui-again 1.02.

## W6 stream at 120×40

Words are appended to wrapped text that follows its end.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 0.355 [0.332, 0.383] | 0.348 [0.342, 0.353] | 0.609 [0.601, 0.623] | 0.606 [0.598, 0.612] | 1.02 [0.949, 1.10] | tie | 1.00 [0.988, 1.03] | tie |
| latency p95 (ms) | 0.687 [0.476, 0.767] | 0.684 [0.622, 0.692] | 1.22 [1.13, 1.23] | 1.21 [1.14, 1.26] | 1.01 [0.725, 1.13] | tie | 1.01 [0.948, 1.04] | tie |
| latency p99 (ms) | 0.769 [0.670, 0.852] | 0.732 [0.705, 0.776] | 1.25 [1.21, 1.29] | 1.26 [1.19, 1.29] | 1.05 [0.871, 1.20] | tie | 0.993 [0.947, 1.07] | tie |
| CPU per update (µs) | 356 [353, 418] | 356 [348, 366] | 622 [620, 642] | 621 [615, 622] | 1.00 [0.966, 1.21] | tie | 1.00 [0.996, 1.04] | tie |
| instructions per update (thousand) | 1076 [1075, 1085] | 1074 [1067, 1098] | 2550 [2547, 2553] | 2554 [2549, 2564] | 1.00 [0.979, 1.02] | tie | 0.999 [0.993, 1.00] | tie |
| output per update (bytes) | 630 [630, 630] | 630 [630, 630] | 544 [544, 544] | 544 [544, 544] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 4.34 [4.12, 4.39] | 4.33 [4.24, 4.33] | 2.18 [2.14, 2.22] | 2.20 [2.11, 2.28] | 1.00 [0.954, 1.03] | tie | 0.993 [0.935, 1.05] | tie |
| peak memory, resident (MB) | 11.3 [11.1, 11.4] | 11.3 [11.2, 11.3] | 3.24 [3.20, 3.29] | 3.26 [3.17, 3.35] | 1.00 [0.985, 1.02] | tie | 0.995 [0.955, 1.04] | tie |

Median clock speed in GHz: opentui 1.03, opentui-again 1.03, ratatui 1.02, ratatui-again 1.02.

## W6 stream-unicode at 120×40

The same with wide characters and emoji.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 0.455 [0.450, 0.457] | 0.455 [0.448, 0.465] | 0.745 [0.735, 0.747] | 0.745 [0.738, 0.761] | 1.00 [0.975, 1.02] | tie | 1.00 [0.979, 1.01] | tie |
| latency p95 (ms) | 0.769 [0.719, 0.828] | 0.758 [0.740, 0.760] | 0.902 [0.763, 1.35] | 0.911 [0.826, 1.13] | 1.01 [0.950, 1.09] | tie | 0.991 [0.703, 1.65] | tie |
| latency p99 (ms) | 0.977 [0.886, 1.00] | 0.998 [0.968, 1.08] | 1.47 [1.39, 1.61] | 1.47 [1.43, 1.63] | 0.979 [0.890, 1.02] | tie | 1.00 [0.883, 1.11] | tie |
| CPU per update (µs) | 465 [449, 469] | 466 [452, 470] | 754 [749, 765] | 748 [742, 780] | 0.997 [0.955, 1.04] | tie | 1.01 [0.959, 1.03] | tie |
| instructions per update (thousand) | 1453 [1449, 1457] | 1456 [1447, 1458] | 2942 [2941, 2991] | 2943 [2937, 2970] | 0.998 [0.994, 1.01] | tie | 1.000 [0.990, 1.02] | tie |
| output per update (bytes) | 682 [682, 682] | 682 [682, 682] | 455 [455, 455] | 455 [455, 455] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 4.29 [4.25, 4.29] | 4.34 [4.25, 4.52] | 2.25 [2.20, 2.25] | 2.23 [2.23, 2.23] | 0.989 [0.940, 1.01] | tie | 1.01 [0.988, 1.01] | tie |
| peak memory, resident (MB) | 11.4 [11.4, 11.4] | 11.5 [11.3, 11.6] | 3.33 [3.28, 3.33] | 3.31 [3.31, 3.31] | 0.996 [0.981, 1.01] | tie | 1.00 [0.992, 1.00] | tie |

Median clock speed in GHz: opentui 1.04, opentui-again 1.03, ratatui 1.02, ratatui-again 1.03.

## W6 stream-burst at 120×40

2,000 words arrive at once.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| time until the final screen (ms) | 39.1 [38.9, 43.9] | 40.8 [39.4, 47.7] | 3.41 [3.37, 3.85] | 3.37 [3.35, 3.41] | 0.957 [0.809, 1.12] | tie | 1.01 [0.989, 1.15] | tie |
| CPU per key (µs) | 17.2 [16.5, 17.5] | 18.2 [17.9, 21.6] | 1.57 [1.53, 1.69] | 1.55 [1.54, 1.56] | 0.946 [0.757, 0.976] | opentui | 1.02 [0.982, 1.10] | tie |
| instructions per key (thousand) | 105 [105, 105] | 105 [104, 105] | 5.25 [5.24, 5.40] | 5.25 [5.24, 5.26] | 1.00 [0.997, 1.01] | tie | 1.00 [0.996, 1.03] | tie |
| output per key (bytes) | 9.89 [9.89, 9.89] | 9.89 [9.89, 9.89] | 2.93 [2.93, 2.93] | 2.93 [2.93, 2.93] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 8.55 [7.36, 9.57] | 7.26 [7.17, 11.1] | 2.21 [2.17, 2.21] | 2.20 [2.20, 2.24] | 1.18 [0.631, 1.34] | tie | 1.01 [0.968, 1.01] | tie |
| peak memory, resident (MB) | 15.5 [14.4, 16.5] | 14.2 [14.2, 18.1] | 3.28 [3.23, 3.28] | 3.26 [3.26, 3.30] | 1.09 [0.782, 1.17] | tie | 1.01 [0.978, 1.01] | tie |

Median clock speed in GHz: opentui 1.75, opentui-again 1.66, ratatui 1.02, ratatui-again 1.02. **The speeds differ by 72%**, which affects latency and CPU time.

## W7 diff at 120×40

Scroll through a coloured code diff.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 0.564 [0.543, 0.575] | 0.563 [0.558, 0.572] | 0.815 [0.813, 0.816] | 0.819 [0.814, 0.835] | 1.00 [0.961, 1.02] | tie | 0.995 [0.977, 1.00] | tie |
| latency p95 (ms) | 0.653 [0.615, 0.653] | 0.654 [0.576, 0.654] | 0.879 [0.838, 0.907] | 0.909 [0.841, 1.01] | 1.000 [0.973, 1.10] | tie | 0.967 [0.863, 1.04] | tie |
| latency p99 (ms) | 0.776 [0.537, 0.852] | 0.729 [0.632, 0.799] | 0.926 [0.853, 1.17] | 1.04 [0.937, 1.04] | 1.06 [0.772, 1.26] | tie | 0.894 [0.848, 1.18] | tie |
| CPU per update (µs) | 543 [538, 561] | 549 [535, 557] | 803 [777, 810] | 807 [792, 809] | 0.989 [0.966, 1.05] | tie | 0.996 [0.961, 1.02] | tie |
| instructions per update (thousand) | 1613 [1594, 1639] | 1616 [1611, 1621] | 3189 [3189, 3209] | 3196 [3184, 3199] | 0.998 [0.984, 1.02] | tie | 0.998 [0.997, 1.01] | tie |
| output per update (bytes) | 8554 [8554, 8554] | 8554 [8554, 8554] | 6320 [6320, 6320] | 6320 [6320, 6320] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 7.72 [7.63, 8.03] | 7.67 [7.62, 7.76] | 2.49 [2.49, 2.53] | 2.51 [2.46, 2.51] | 1.01 [0.984, 1.05] | tie | 0.993 [0.993, 1.03] | tie |
| peak memory, resident (MB) | 14.8 [14.7, 15.0] | 14.7 [14.7, 14.8] | 3.54 [3.54, 3.58] | 3.56 [3.51, 3.56] | 1.00 [0.991, 1.02] | tie | 0.995 [0.995, 1.02] | tie |

Median clock speed in GHz: opentui 1.04, opentui-again 1.02, ratatui 1.03, ratatui-again 1.04.

## W8 resize-chat at 120×40

The window changes between 120 and 100 columns.

| | opentui | opentui-again | ratatui | ratatui-again | opentui ÷ opentui-again | lower | ratatui ÷ ratatui-again | lower |
|---|---|---|---|---|---|---|---|---|
| latency p50 (ms) | 4.07 [4.03, 4.16] | 4.14 [3.94, 4.17] | 6.52 [6.30, 6.72] | 6.65 [6.42, 6.95] | 0.983 [0.968, 1.04] | tie | 0.980 [0.942, 1.04] | tie |
| latency p95 (ms) | 4.32 [4.00, 4.40] | 4.44 [4.10, 4.56] | 6.87 [6.76, 6.89] | 7.02 [6.44, 7.12] | 0.972 [0.933, 1.05] | tie | 0.979 [0.954, 1.06] | tie |
| latency p99 (ms) | 4.60 [3.88, 5.61] | 4.56 [3.92, 4.59] | 6.90 [6.79, 6.94] | 7.06 [6.51, 7.06] | 1.01 [0.855, 1.33] | tie | 0.977 [0.962, 1.06] | tie |
| CPU per resize (µs) | 4358 [4285, 4500] | 4425 [4268, 4543] | 6501 [6436, 6580] | 6508 [6165, 6973] | 0.985 [0.943, 1.05] | tie | 0.999 [0.922, 1.07] | tie |
| instructions per resize (thousand) | 11472 [11453, 11709] | 11494 [11395, 11542] | 20408 [20329, 20499] | 20420 [20380, 20497] | 0.998 [0.992, 1.03] | tie | 0.999 [0.992, 1.01] | tie |
| output per resize (bytes) | 13458 [13458, 13458] | 13458 [13458, 13458] | 4865 [4865, 4865] | 4865 [4865, 4865] | 1.00 [1.00, 1.00] | tie | 1.00 [1.00, 1.00] | tie |
| peak memory, private (MB) | 14.9 [14.9, 15.0] | 14.9 [14.8, 15.0] | 3.23 [3.05, 3.36] | 3.28 [2.97, 3.37] | 0.999 [0.990, 1.01] | tie | 0.985 [0.908, 1.13] | tie |
| peak memory, resident (MB) | 22.0 [22.0, 22.0] | 22.1 [21.9, 22.1] | 4.31 [4.13, 4.44] | 4.36 [4.05, 4.45] | 0.999 [0.999, 1.01] | tie | 0.989 [0.930, 1.10] | tie |

Median clock speed in GHz: opentui 1.03, opentui-again 1.03, ratatui 1.02, ratatui-again 1.02.

## Failed runs

None of 196.
