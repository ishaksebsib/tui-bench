# tui-bench results (quick)

- **Machine:** Apple M4 Pro (Mac16,7), 14 cores, 48 GB
- **System:** macOS 27.2.1, rustc 1.100.1 (20ddd0171 2026-11-25)
- **Spec:** draft 1.0, commit 5d9bde6, seed 20
- **Build:** opt-level 3, fat LTO, 1 codegen unit, default CPU, system allocator, default features, Cargo.lock 2624df43a4e3
- **OpenTUI's native code** is the official prebuilt release, not compiled here: version 0.9.19, libopentui.a git hash 6c91dbc7e5fc

**This is a trial, not an official result.**

Lower is better everywhere. Brackets hold the 95% confidence interval. `raw-ansi` is a hand-written baseline, not a contestant.

Latency and CPU time depend on the clock speed that the system chose. Under this light load it is often far below the maximum, for every entry. Instructions do not depend on it, but some take longer than others.

## W1 startup at 120×40

Launch, draw the dashboard, react to one key, exit.
OpenTUI draws at most 60 times per second, so it may wait up to 16.7 ms for its next frame slot. macOS then wakes it up to about 8 ms late. Both are part of its numbers here.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| first frame, median (ms) | 9.01 [5.80, 12.6] | 16.3 [14.8, 20.1] | 10.7 [9.33, 15.2] | 1.53 [1.05, 2.00] | ratatui |
| first frame, p95 (ms) | 12.8 [10.8, 12.9] | 23.1 [16.8, 26.2] | 15.6 [12.0, 16.3] | 1.48 [1.08, 2.09] | ratatui |
| input ready, median (ms) | 9.46 [6.08, 13.1] | 40.7 [39.2, 43.0] | 11.3 [9.90, 15.9] | 3.61 [2.52, 4.25] | ratatui |
| input ready, p95 (ms) | 13.3 [11.4, 13.3] | 44.4 [41.0, 44.8] | 16.4 [12.7, 17.2] | 2.70 [2.46, 3.50] | ratatui |
| CPU, launch to exit (ms) | 7.19 [4.56, 10.2] | 17.1 [14.7, 19.2] | 9.56 [8.22, 13.6] | 1.79 [1.21, 2.24] | ratatui |
| peak memory, private (MB) | 1.46 [1.44, 1.46] | 5.56 [5.45, 5.59] | 2.31 [2.31, 2.33] | 2.41 [2.36, 2.42] | ratatui |
| peak memory, resident (MB) | 2.23 [2.21, 2.23] | 12.5 [12.4, 12.5] | 3.39 [3.39, 3.41] | 3.68 [3.64, 3.68] | ratatui |

## W2 idle at 120×40

The dashboard is open and nothing happens.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| CPU while idle (ms) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie |
| output while idle (bytes) | 0 [0, 0] | 0 [0, 0] | 0 [0, 0] | – | tie |
| peak memory, private (MB) | 1.46 [1.41, 1.46] | 5.47 [5.47, 5.52] | 2.29 [2.25, 2.34] | 2.39 [2.34, 2.45] | ratatui |
| peak memory, resident (MB) | 2.23 [2.18, 2.23] | 12.4 [12.4, 12.5] | 3.36 [3.31, 3.40] | 3.69 [3.64, 3.76] | ratatui |

## W3 sparse at 120×40

One number changes on a full dashboard.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.064 [0.063, 0.065] | 0.246 [0.235, 0.280] | 0.732 [0.715, 0.750] | 0.337 [0.315, 0.381] | opentui |
| latency p95 (ms) | 0.089 [0.065, 0.130] | 0.360 [0.233, 0.429] | 0.820 [0.772, 0.850] | 0.439 [0.306, 0.536] | opentui |
| latency p99 (ms) | 0.126 [0.032, 0.148] | 0.476 [0.293, 0.499] | 0.931 [0.757, 0.936] | 0.511 [0.337, 0.651] | opentui |
| CPU per update (µs) | 37.1 [35.2, 42.5] | 232 [213, 277] | 730 [695, 745] | 0.318 [0.287, 0.402] | opentui |
| instructions per update (thousand) | 43.3 [42.8, 43.3] | 434 [434, 437] | 2809 [2782, 2810] | 0.155 [0.154, 0.157] | opentui |
| output per update (bytes) | 36.0 [36.0, 36.0] | 61.1 [61.1, 61.1] | 54.1 [54.1, 54.1] | 1.13 [1.13, 1.13] | ratatui |
| peak memory, private (MB) | 1.47 [1.43, 1.47] | 5.54 [5.54, 5.58] | 2.33 [2.28, 2.33] | 2.38 [2.38, 2.45] | ratatui |
| peak memory, resident (MB) | 2.24 [2.24, 2.24] | 12.5 [12.5, 12.5] | 3.41 [3.36, 3.41] | 3.66 [3.66, 3.71] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W4 full at 120×40

Every character and colour changes.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.961 [0.953, 0.969] | 1.64 [1.62, 1.65] | 1.90 [1.88, 1.94] | 0.864 [0.844, 0.877] | opentui |
| latency p95 (ms) | 1.03 [0.964, 1.04] | 1.77 [1.73, 1.79] | 2.04 [1.85, 2.20] | 0.868 [0.802, 0.953] | opentui |
| latency p99 (ms) | 1.07 [1.04, 1.07] | 1.99 [1.41, 2.06] | 2.44 [1.29, 2.55] | 0.818 [0.666, 1.38] | tie |
| CPU per update (µs) | 656 [555, 658] | 1606 [1573, 1619] | 1884 [1880, 1983] | 0.853 [0.793, 0.861] | opentui |
| instructions per update (thousand) | 2226 [2182, 2239] | 5635 [5624, 5694] | 7838 [7831, 7861] | 0.719 [0.715, 0.727] | opentui |
| output per update (bytes) | 27877 [27877, 27877] | 47676 [47676, 47676] | 31496 [31496, 31496] | 1.51 [1.51, 1.51] | ratatui |
| peak memory, private (MB) | 1.61 [1.56, 1.61] | 3.79 [3.70, 3.79] | 1.85 [1.85, 1.85] | 2.04 [2.00, 2.04] | ratatui |
| peak memory, resident (MB) | 2.38 [2.33, 2.38] | 10.4 [10.3, 10.4] | 2.82 [2.82, 2.82] | 3.70 [3.67, 3.70] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.02, ratatui 1.02.

## W5 list at 120×40

Scroll through 10,000 items.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.127 [0.115, 0.139] | 0.478 [0.469, 0.501] | 0.720 [0.709, 0.735] | 0.664 [0.647, 0.697] | opentui |
| latency p95 (ms) | 0.162 [0.119, 0.182] | 0.578 [0.511, 0.701] | 0.788 [0.751, 0.838] | 0.734 [0.627, 0.899] | opentui |
| latency p99 (ms) | 0.213 [0.074, 0.229] | 0.690 [0.386, 0.920] | 0.833 [0.725, 0.836] | 0.828 [0.512, 1.20] | tie |
| CPU per update (µs) | 77.9 [66.4, 84.4] | 464 [443, 482] | 695 [686, 713] | 0.667 [0.621, 0.703] | opentui |
| instructions per update (thousand) | 114 [112, 116] | 1370 [1357, 1373] | 2842 [2827, 2847] | 0.482 [0.477, 0.485] | opentui |
| output per update (bytes) | 2218 [2218, 2218] | 4863 [4863, 4863] | 2739 [2739, 2739] | 1.78 [1.78, 1.78] | ratatui |
| peak memory, private (MB) | 2.57 [2.48, 2.66] | 4.60 [4.47, 4.60] | 6.75 [6.66, 6.75] | 0.682 [0.663, 0.691] | opentui |
| peak memory, resident (MB) | 3.34 [3.25, 3.43] | 11.4 [11.3, 11.4] | 7.82 [7.73, 7.82] | 1.46 [1.45, 1.48] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.03, ratatui 1.03.

## W5 list-short at 120×40

Scroll through 100 items.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.128 [0.125, 0.133] | 0.484 [0.476, 0.489] | 0.719 [0.708, 0.728] | 0.672 [0.660, 0.684] | opentui |
| latency p95 (ms) | 0.162 [0.141, 0.171] | 0.573 [0.485, 0.630] | 0.785 [0.742, 0.796] | 0.730 [0.626, 0.803] | opentui |
| latency p99 (ms) | 0.191 [0.148, 0.446] | 0.625 [0.442, 0.625] | 0.824 [0.727, 1.00] | 0.759 [0.557, 0.848] | opentui |
| CPU per update (µs) | 77.1 [75.0, 77.9] | 466 [460, 503] | 693 [690, 723] | 0.673 [0.635, 0.730] | opentui |
| instructions per update (thousand) | 114 [113, 118] | 1383 [1370, 1396] | 2839 [2838, 2851] | 0.487 [0.481, 0.492] | opentui |
| output per update (bytes) | 2211 [2211, 2211] | 5101 [5101, 5101] | 2754 [2754, 2754] | 1.85 [1.85, 1.85] | ratatui |
| peak memory, private (MB) | 1.79 [1.79, 1.79] | 3.62 [3.58, 3.62] | 2.08 [2.04, 2.13] | 1.74 [1.68, 1.78] | ratatui |
| peak memory, resident (MB) | 2.56 [2.56, 2.56] | 10.4 [10.4, 10.4] | 3.15 [3.10, 3.19] | 3.32 [3.26, 3.36] | ratatui |

Median clock speed in GHz: raw-ansi 1.06, opentui 1.02, ratatui 1.02.

## W5 list-huge at 120×40

Scroll through 100,000 items.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.126 [0.123, 0.131] | 0.474 [0.463, 0.484] | 0.718 [0.706, 0.738] | 0.661 [0.642, 0.676] | opentui |
| latency p95 (ms) | 0.156 [0.154, 0.158] | 0.535 [0.525, 0.573] | 0.816 [0.738, 0.838] | 0.656 [0.634, 0.732] | opentui |
| latency p99 (ms) | 0.182 [0.149, 0.209] | 0.609 [0.457, 0.611] | 0.888 [0.778, 0.888] | 0.686 [0.528, 0.732] | opentui |
| CPU per update (µs) | 76.7 [74.4, 77.7] | 458 [451, 465] | 693 [674, 714] | 0.661 [0.632, 0.690] | opentui |
| instructions per update (thousand) | 114 [110, 114] | 1362 [1361, 1363] | 2837 [2828, 2845] | 0.480 [0.478, 0.482] | opentui |
| output per update (bytes) | 2218 [2218, 2218] | 4863 [4863, 4863] | 2739 [2739, 2739] | 1.78 [1.78, 1.78] | ratatui |
| peak memory, private (MB) | 9.57 [9.44, 9.57] | 13.7 [13.7, 13.8] | 49.3 [49.3, 49.3] | 0.278 [0.277, 0.280] | opentui |
| peak memory, resident (MB) | 10.3 [10.2, 10.3] | 20.5 [20.5, 20.6] | 50.4 [50.4, 50.4] | 0.407 [0.405, 0.409] | opentui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.02, ratatui 1.04.

## W5 list-unicode at 120×40

Scroll through 10,000 items with wide characters and emoji.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.127 [0.122, 0.131] | 0.616 [0.601, 0.630] | 0.734 [0.720, 0.758] | 0.840 [0.809, 0.868] | opentui |
| latency p95 (ms) | 0.166 [0.111, 0.204] | 0.719 [0.642, 0.834] | 0.796 [0.740, 0.824] | 0.903 [0.805, 1.05] | tie |
| latency p99 (ms) | 0.239 [0.010, 0.437] | 0.807 [0.781, 1.01] | 0.856 [0.669, 1.03] | 0.943 [0.768, 1.43] | tie |
| CPU per update (µs) | 77.8 [68.4, 78.7] | 599 [599, 609] | 706 [698, 716] | 0.848 [0.836, 0.873] | opentui |
| instructions per update (thousand) | 114 [111, 115] | 1938 [1931, 1962] | 2795 [2793, 2815] | 0.694 [0.686, 0.703] | opentui |
| output per update (bytes) | 2177 [2177, 2177] | 5395 [5395, 5395] | 2883 [2883, 2883] | 1.87 [1.87, 1.87] | ratatui |
| peak memory, private (MB) | 2.64 [2.55, 2.73] | 4.59 [4.59, 4.68] | 6.73 [6.65, 6.73] | 0.681 [0.681, 0.704] | opentui |
| peak memory, resident (MB) | 3.41 [3.32, 3.50] | 11.5 [11.4, 11.5] | 7.80 [7.71, 7.80] | 1.47 [1.46, 1.50] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.04, ratatui 1.02.

## W5 list-burst at 120×40

2,000 key presses arrive at once in the list.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| time until the final screen (ms) | 0.740 [0.740, 0.755] | 22.3 [22.1, 32.5] | 2.08 [1.96, 2.10] | 10.7 [10.5, 17.3] | ratatui |
| CPU per key (µs) | 0.144 [0.131, 0.146] | 1.44 [1.43, 1.47] | 0.899 [0.848, 0.911] | 1.60 [1.57, 1.73] | ratatui |
| instructions per key (thousand) | 0.181 [0.175, 0.186] | 4.55 [4.53, 4.75] | 2.85 [2.84, 2.86] | 1.60 [1.58, 1.67] | ratatui |
| output per key (bytes) | 2.31 [2.31, 2.31] | 5.96 [5.96, 5.96] | 1.50 [1.50, 1.50] | 3.99 [3.99, 3.99] | ratatui |
| peak memory, private (MB) | 2.31 [2.31, 2.31] | 4.62 [4.49, 4.66] | 6.80 [6.71, 6.84] | 0.680 [0.656, 0.695] | opentui |
| peak memory, resident (MB) | 3.08 [3.08, 3.08] | 11.4 [11.3, 11.4] | 7.86 [7.78, 7.91] | 1.45 [1.43, 1.47] | ratatui |

Median clock speed in GHz: raw-ansi 1.01, opentui 1.02, ratatui 1.02.

## W6 stream at 120×40

Words are appended to wrapped text that follows its end.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.159 [0.147, 0.165] | 0.361 [0.358, 0.363] | 0.607 [0.605, 0.613] | 0.594 [0.587, 0.598] | opentui |
| latency p95 (ms) | 0.199 [0.153, 0.250] | 0.683 [0.464, 0.699] | 1.21 [1.16, 1.23] | 0.564 [0.402, 0.588] | opentui |
| latency p99 (ms) | 0.244 [0.102, 0.301] | 0.787 [0.617, 0.863] | 1.26 [1.19, 1.26] | 0.625 [0.499, 0.718] | opentui |
| CPU per update (µs) | 94.4 [86.5, 104] | 369 [358, 377] | 623 [597, 624] | 0.592 [0.573, 0.630] | opentui |
| instructions per update (thousand) | 156 [155, 158] | 1073 [1070, 1091] | 2552 [2549, 2556] | 0.421 [0.419, 0.428] | opentui |
| output per update (bytes) | 4100 [4100, 4100] | 630 [630, 630] | 544 [544, 544] | 1.16 [1.16, 1.16] | ratatui |
| peak memory, private (MB) | 1.77 [1.73, 1.77] | 4.33 [4.24, 4.33] | 2.21 [2.17, 2.26] | 1.96 [1.88, 1.99] | ratatui |
| peak memory, resident (MB) | 2.54 [2.50, 2.54] | 11.3 [11.2, 11.3] | 3.28 [3.23, 3.32] | 3.45 [3.37, 3.50] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.05, ratatui 1.03.

## W6 stream-unicode at 120×40

The same with wide characters and emoji.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.167 [0.166, 0.170] | 0.455 [0.450, 0.461] | 0.744 [0.731, 0.761] | 0.612 [0.595, 0.625] | opentui |
| latency p95 (ms) | 0.201 [0.188, 0.215] | 0.751 [0.370, 0.751] | 0.874 [0.838, 0.896] | 0.859 [0.496, 0.896] | opentui |
| latency p99 (ms) | 0.217 [0.205, 0.264] | 0.972 [0.927, 1.06] | 1.46 [1.40, 1.48] | 0.664 [0.635, 0.751] | opentui |
| CPU per update (µs) | 98.6 [97.2, 105] | 459 [453, 472] | 755 [713, 772] | 0.608 [0.587, 0.661] | opentui |
| instructions per update (thousand) | 170 [170, 175] | 1453 [1452, 1462] | 2946 [2945, 2950] | 0.493 [0.492, 0.497] | opentui |
| output per update (bytes) | 4937 [4937, 4937] | 682 [682, 682] | 455 [455, 455] | 1.50 [1.50, 1.50] | ratatui |
| peak memory, private (MB) | 1.85 [1.76, 1.85] | 4.29 [4.25, 4.43] | 2.23 [2.23, 2.32] | 1.93 [1.83, 1.99] | ratatui |
| peak memory, resident (MB) | 2.62 [2.53, 2.62] | 11.4 [11.4, 11.5] | 3.31 [3.31, 3.40] | 3.45 [3.34, 3.47] | ratatui |

Median clock speed in GHz: raw-ansi 1.03, opentui 1.04, ratatui 1.02.

## W6 stream-burst at 120×40

2,000 words arrive at once.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| time until the final screen (ms) | 7.73 [7.50, 10.4] | 39.2 [38.5, 42.3] | 3.38 [2.87, 3.63] | 11.6 [10.6, 14.6] | ratatui |
| CPU per key (µs) | 3.68 [3.61, 5.03] | 16.9 [16.1, 17.6] | 1.55 [1.26, 1.68] | 10.9 [9.54, 13.8] | ratatui |
| instructions per key (thousand) | 16.7 [16.7, 16.9] | 104 [104, 105] | 5.25 [5.23, 5.42] | 19.9 [19.1, 20.1] | ratatui |
| output per key (bytes) | 4.07 [4.07, 4.07] | 9.89 [9.89, 9.89] | 2.93 [2.93, 2.93] | 3.37 [3.37, 3.37] | ratatui |
| peak memory, private (MB) | 1.57 [1.57, 1.57] | 7.62 [6.91, 11.1] | 2.20 [2.20, 2.20] | 3.47 [3.16, 5.32] | ratatui |
| peak memory, resident (MB) | 2.34 [2.34, 2.34] | 14.6 [13.9, 18.1] | 3.26 [3.26, 3.26] | 4.48 [4.26, 5.62] | ratatui |

Median clock speed in GHz: raw-ansi 1.17, opentui 1.85, ratatui 1.02. **The speeds differ by 81%**, which affects latency and CPU time.

## W7 diff at 120×40

Scroll through a coloured code diff.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 0.195 [0.185, 0.205] | 0.560 [0.556, 0.563] | 0.828 [0.818, 0.889] | 0.676 [0.629, 0.684] | opentui |
| latency p95 (ms) | 0.230 [0.214, 0.246] | 0.641 [0.585, 0.715] | 0.947 [0.856, 1.03] | 0.677 [0.597, 0.802] | opentui |
| latency p99 (ms) | 0.243 [0.227, 0.290] | 0.741 [0.661, 1.05] | 1.03 [0.865, 1.05] | 0.719 [0.644, 1.06] | tie |
| CPU per update (µs) | 134 [128, 147] | 545 [544, 550] | 816 [797, 878] | 0.667 [0.618, 0.690] | opentui |
| instructions per update (thousand) | 347 [346, 348] | 1615 [1612, 1633] | 3196 [3189, 3231] | 0.505 [0.499, 0.512] | opentui |
| output per update (bytes) | 3992 [3992, 3992] | 8554 [8554, 8554] | 6320 [6320, 6320] | 1.35 [1.35, 1.35] | ratatui |
| peak memory, private (MB) | 2.21 [2.21, 2.21] | 7.72 [7.63, 7.72] | 2.52 [2.48, 2.52] | 3.06 [3.02, 3.11] | ratatui |
| peak memory, resident (MB) | 2.98 [2.98, 2.98] | 14.7 [14.7, 14.8] | 3.57 [3.53, 3.57] | 4.13 [4.12, 4.19] | ratatui |

Median clock speed in GHz: raw-ansi 1.03, opentui 1.04, ratatui 1.03.

## W8 resize-chat at 120×40

The window changes between 120 and 100 columns.

| | raw-ansi | opentui | ratatui | opentui ÷ ratatui | lower |
|---|---|---|---|---|---|
| latency p50 (ms) | 3.88 [3.82, 4.03] | 4.13 [4.03, 4.17] | 6.51 [6.22, 6.73] | 0.635 [0.606, 0.662] | opentui |
| latency p95 (ms) | 4.07 [3.95, 4.49] | 4.52 [3.94, 5.17] | 6.90 [6.63, 7.42] | 0.655 [0.550, 0.774] | opentui |
| latency p99 (ms) | 4.37 [3.54, 5.00] | 4.85 [3.47, 5.13] | 7.29 [6.06, 8.14] | 0.666 [0.541, 0.821] | opentui |
| CPU per resize (µs) | 3784 [3562, 3834] | 4422 [4335, 4617] | 6434 [6320, 6604] | 0.687 [0.656, 0.731] | opentui |
| instructions per resize (thousand) | 12207 [12158, 12378] | 11485 [11453, 11685] | 20480 [20394, 20653] | 0.561 [0.555, 0.573] | opentui |
| output per resize (bytes) | 3011 [3011, 3011] | 13458 [13458, 13458] | 4865 [4865, 4865] | 2.77 [2.77, 2.77] | ratatui |
| peak memory, private (MB) | 2.74 [2.60, 3.13] | 14.9 [14.9, 15.2] | 3.23 [3.10, 3.32] | 4.62 [4.50, 4.91] | ratatui |
| peak memory, resident (MB) | 3.49 [3.36, 3.89] | 22.0 [22.0, 22.3] | 4.31 [4.18, 4.40] | 5.11 [5.00, 5.33] | ratatui |

Median clock speed in GHz: raw-ansi 1.02, opentui 1.07, ratatui 1.05.

## Failed runs

None of 147.
