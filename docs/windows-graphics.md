_Last updated: 2026-12-16 19:31_

# Windows graphics

Klad 1.0.4 stopped before showing a window on a laptop with integrated AMD graphics and an NVIDIA RTX 4050 Laptop GPU. Windows reported an access violation (`0xC0000005`) in `atio6axx.dll` version `32.0.32029.2010`. That identifies the faulting driver. It leaves open which adapter Klad would have used to paint.

## Common GPUs to cover

These are coverage priorities. Hardware verification is pending. The [November 2026 Steam hardware survey](https://store.steampowered.com/hwsurvey/videocard/) gives a useful sample of gaming PCs. It underrepresents some work laptops, so integrated graphics and hybrid systems have their own rows.

| Configuration | Examples |
| --- | --- |
| Hybrid laptop | AMD integrated Radeon with RTX 4050 Laptop, Intel Iris Xe with RTX 4060 Laptop |
| Intel integrated | UHD Graphics, Iris Xe Graphics |
| AMD integrated | Ryzen with Radeon Graphics |
| NVIDIA desktop | GeForce RTX 5070, 3060, 4060, 3050, 5060 and GTX 1650 |
| NVIDIA laptop | GeForce RTX 4050, 4060 and 5060 Laptop GPUs |
| AMD desktop | Radeon RX 6600, 9060 XT and 9070 XT |

## Startup

Both `klad-editor` and `klad open` start the editor in a child process. Each attempt initializes just one graphics backend. OpenGL is excluded on Windows because even enumerating adapters can load a driver before Klad chooses a GPU.

1. Direct3D 12 tries compatible hardware adapters, preferring a discrete GPU.
2. Vulkan tries compatible hardware adapters if Direct3D 12 fails.
3. Direct3D 12 tries a software adapter such as [Microsoft WARP](https://learn.microsoft.com/windows/win32/direct3darticles/directx-warp) when wgpu exposes one. Software rendering can be slower.

A crash during enumeration can prevent access to every adapter on that backend. A failure after selection can advance to the next adapter. Once the editor has created its window surface and canvas pipeline, it signals readiness before opening any drawing. From that point a failure is reported once and the drawing stays closed.

For diagnostics, `WGPU_BACKEND=dx12` or `WGPU_BACKEND=vulkan` restricts the backend. `WGPU_POWER_PREF=low` prefers integrated graphics. On Windows, `cargo test -p klad-app -- --ignored warp_creates_the_editor_and_canvas_pipelines` exercises the software path without a window.

## Reports

The default log is `%APPDATA%\klad\klad.log`. It includes the build, each attempt, the adapter and driver when available, and failure codes. The native dialog offers an email draft to support. Review the details before sending. The log stays on the PC.
