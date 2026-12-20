# Third-party notices

`s21build.exe` is built in Rust and includes the following libraries.

| Library | License |
|---|---|
| adler2 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| anyhow 1.0.105 | MIT OR Apache-2.0 |
| block-buffer 0.10.4 | MIT OR Apache-2.0 |
| cfg-if 1.0.5 | MIT OR Apache-2.0 |
| cpufeatures 0.2.17 | MIT OR Apache-2.0 |
| crc32fast 1.5.6 | MIT OR Apache-2.0 |
| crossbeam-deque 0.8.8 | MIT OR Apache-2.0 |
| crossbeam-epoch 0.9.21 | MIT OR Apache-2.0 |
| crossbeam-utils 0.8.23 | MIT OR Apache-2.0 |
| crypto-common 0.1.7 | MIT OR Apache-2.0 |
| digest 0.10.7 | MIT OR Apache-2.0 |
| either 1.19.0 | MIT OR Apache-2.0 |
| flate2 1.1.11 | MIT OR Apache-2.0 |
| generic-array 0.14.7 | MIT |
| itoa 1.0.19 | MIT OR Apache-2.0 |
| memchr 2.8.4 | Unlicense OR MIT |
| memmap2 0.9.12 | MIT OR Apache-2.0 |
| miniz_oxide 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| num-bigint 0.5.1 | MIT OR Apache-2.0 |
| num-integer 0.1.47 | MIT OR Apache-2.0 |
| num-traits 0.2.19 | MIT OR Apache-2.0 |
| rayon 1.12.0 | MIT OR Apache-2.0 |
| rayon-core 1.13.0 | MIT OR Apache-2.0 |
| serde_core 1.0.230 | MIT OR Apache-2.0 |
| serde_json 1.0.157 | MIT OR Apache-2.0 |
| sha2 0.10.9 | MIT OR Apache-2.0 |
| simd-adler32 0.3.10 | MIT |
| typenum 1.20.1 | MIT OR Apache-2.0 |
| vicerpf-core 0.2.1 (copy with changes, in `src/builder/vicerpf-core`) | MIT |
| zlib-rs 0.6.9 | Zlib |
| zmij 1.0.23 | MIT |

`s21build.exe` 1.3 and later are built with the Rust `x86_64-pc-windows-gnu` toolchain, which links into the program the MinGW-w64 runtime (mostly public domain, parts under the Zope Public License 2.1) and the GCC runtime library (GPL-3.0 with the GCC Runtime Library Exception, which needs no notice). Earlier versions were built with the MSVC toolchain.

## vicerpf-core

```
MIT License

Copyright (c) 2026 Ethan Aldrich

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

The MIT, Apache-2.0, Zlib, 0BSD and Unlicense texts of the other libraries are at https://spdx.org/licenses/ .
