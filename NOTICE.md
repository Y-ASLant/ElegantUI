# ElegantUI source notices

ElegantUI contains modified source, resources, and tests from [Argus](https://github.com/Ray-lea/Argus/tree/a1b5e1145be7d132e866cdf9bf1c9a960c6dfefe), version 0.9.2, Argus contributors. Distributed under the GNU Affero General Public License, version 3 or any later version. See [LICENSE](LICENSE).

Modified 2026-12-26 for ElegantUI. Changes include removing application and sampler dependencies, extracting reusable view state and callbacks, adapting animations and chart rendering to public GPUI Kit APIs, adding standalone examples, and adapting tests. [PORTING.md](PORTING.md) describes the components and interactions in this distribution.

Modified 2026-12-27 for window materials, motion, input and visual regression testing. ElegantUI now uses GPUI Kit from crates.io. See [VISUAL.md](VISUAL.md).

The theme, motion configuration, hotkey catalog, test cases and spin arrows in resources are from the same revision.

Icon assets are provided by GPUI Kit Assets. The Lucide and Feather notices are in [LICENSE-LUCIDE](LICENSE-LUCIDE). GPUI Kit is an external dependency under Apache-2.0.

## GPUI rendering integration

The platform forwarding signatures, build.rs, Direct3D 11 device, atlas, renderer and shaders in src/renderer/d3d11 are adapted from the official gpui and gpui_renderer_d3d11 0.3.0 crates. Copyright Zed Industries, Inc. and contributors. Modifications include device selection, composition, font rendering and integration with ElegantUI. See [LICENSE-APACHE](LICENSE-APACHE).

## PerfScope TreemapLayout

The layout in src/treemap.rs and associated geometric tests are adapted through Argus from PerfScope's TreemapLayout.

MIT License

Copyright (c) 2026 Dynesshely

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
