use crate::report;
use anyhow::{Context, Result, bail};
use egui_wgpu::wgpu::{self, Backends, DeviceType, PowerPreference};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::Arc;

const ATTEMPT: &str = "KLAD_WINDOWS_GRAPHICS_ATTEMPT";

#[derive(Serialize, Deserialize)]
enum Progress {
    Selected { adapter: String, count: usize },
    Failed(String),
    Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Mode {
    Dx12,
    Vulkan,
    Software,
}

impl Mode {
    fn backend(self) -> Backends {
        match self {
            Self::Dx12 | Self::Software => Backends::DX12,
            Self::Vulkan => Backends::VULKAN,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Dx12 => "Direct3D 12",
            Self::Vulkan => "Vulkan",
            Self::Software => "Direct3D 12 software",
        }
    }

    fn rank(self, kind: DeviceType, preference: PowerPreference) -> Option<u8> {
        if (kind == DeviceType::Cpu) != (self == Self::Software) {
            return None;
        }
        let low = preference == PowerPreference::LowPower;
        Some(match kind {
            DeviceType::DiscreteGpu => u8::from(low),
            DeviceType::IntegratedGpu => u8::from(!low),
            DeviceType::VirtualGpu | DeviceType::Other | DeviceType::Cpu => 2,
        })
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Attempt {
    mode: Mode,
    index: usize,
}

impl Attempt {
    pub fn setup(self, mut setup: egui_wgpu::WgpuSetupCreateNew) -> egui_wgpu::WgpuSetupCreateNew {
        setup.instance_descriptor.backends = self.mode.backend();
        let preference = setup.power_preference;
        setup.native_adapter_selector = Some(Arc::new(move |adapters, surface| {
            let mut candidates: Vec<_> = adapters
                .iter()
                .filter_map(|adapter| {
                    let info = adapter.get_info();
                    let rank = self.mode.rank(info.device_type, preference)?;
                    if surface.is_some_and(|s| !adapter.is_surface_supported(s)) {
                        return None;
                    }
                    Some((rank, adapter, info))
                })
                .collect();
            candidates.sort_by_key(|(rank, _, _)| *rank);
            let Some((_, adapter, info)) = candidates.get(self.index) else {
                return Err(format!("no compatible {} adapter", self.mode.name()));
            };
            let description = format!(
                "{:?} {} ({:?}, {:04x}:{:04x}), driver {} {}",
                info.backend, info.name, info.device_type, info.vendor, info.device, info.driver, info.driver_info
            )
            .replace(['\n', '\r'], " ");
            report::log(&format!("graphics: {description}"));
            signal(Progress::Selected {
                adapter: description,
                count: candidates.len(),
            })
            .map_err(|e| e.to_string())?;
            Ok((*adapter).clone())
        }));
        setup.device_descriptor = Arc::new(|adapter| wgpu::DeviceDescriptor {
            label: Some("klad wgpu device"),
            required_limits: wgpu::Limits {
                max_texture_dimension_2d: adapter.limits().max_texture_dimension_2d,
                ..wgpu::Limits::downlevel_defaults()
            },
            ..Default::default()
        });
        setup
    }
}

fn signal(progress: Progress) -> std::io::Result<()> {
    let line = serde_json::to_string(&progress)?;
    let mut pipe = std::io::stdout().lock();
    writeln!(pipe, "{line}")?;
    pipe.flush()
}

pub(crate) fn ready() -> Result<()> {
    signal(Progress::Ready)?;
    report::log("graphics ready");
    Ok(())
}

pub(crate) fn failed(error: &str) {
    let details = report::private(error, None).replace(['\n', '\r'], " ");
    let _ = signal(Progress::Failed(details.chars().take(180).collect()));
}

pub(crate) fn child() -> Result<Option<Attempt>> {
    let Some(value) = std::env::var_os(ATTEMPT) else {
        return Ok(None);
    };
    #[cfg(windows)]
    unsafe {
        std::env::remove_var(ATTEMPT)
    };
    Ok(Some(serde_json::from_str(&value.to_string_lossy())?))
}

#[derive(Default)]
struct Outcome {
    adapter: Option<String>,
    count: usize,
    details: Option<String>,
    ready: bool,
    code: u32,
}

fn launch(command: &mut Command, attempt: Attempt) -> Result<Outcome> {
    let mut child = command
        .env(ATTEMPT, serde_json::to_string(&attempt)?)
        .stdout(Stdio::piped())
        .spawn()
        .context("Windows could not start the editor")?;
    let mut outcome = Outcome::default();
    let pipe = child.stdout.take().context("missing editor startup pipe")?;
    for line in BufReader::new(pipe).split(b'\n') {
        match serde_json::from_slice::<Progress>(&line?) {
            Ok(Progress::Selected { adapter, count }) => {
                outcome.adapter = Some(adapter);
                outcome.count = count;
            }
            Ok(Progress::Failed(details)) => outcome.details = Some(details),
            Ok(Progress::Ready) => {
                outcome.ready = true;
                break;
            }
            Err(_) => {}
        }
    }
    outcome.code = child.wait()?.code().unwrap_or(-1) as u32;
    Ok(outcome)
}

fn try_graphics(backends: Backends, mut start: impl FnMut(Attempt) -> Result<Outcome>) -> Result<()> {
    let mut failures = Vec::new();
    for mode in [Mode::Dx12, Mode::Vulkan, Mode::Software] {
        if !backends.contains(mode.backend()) {
            continue;
        }
        let mut available = usize::MAX;
        for index in 0.. {
            let name = format!("{} adapter {}", mode.name(), index + 1);
            report::log(&format!("klad {} starting {name}", crate::VERSION));
            let outcome = start(Attempt { mode, index })?;
            if outcome.code == 0 {
                return Ok(());
            }
            let device = outcome.adapter.as_deref().unwrap_or(&name);
            let mut failure = format!("{device} exited with 0x{:08X}", outcome.code);
            if let Some(details) = outcome.details {
                failure.push_str(&format!(" ({details})"));
            }
            if outcome.ready {
                bail!("Klad stopped after graphics startup. {failure}");
            }
            report::log(&failure);
            failures.push(failure);
            available = available.min(outcome.count);
            if index + 1 >= available {
                break;
            }
        }
    }
    bail!("Klad could not start the graphics system.\n{}", failures.join("\n"))
}

#[cfg(windows)]
pub(crate) fn supervise() -> Result<()> {
    let supported = Backends::DX12 | Backends::VULKAN;
    let backends = Backends::from_env()
        .map(|b| b & supported)
        .filter(|b| !b.is_empty())
        .unwrap_or(supported);
    let result = try_graphics(backends, |attempt| {
        let mut command = klad_core::process::command(std::env::current_exe()?);
        command.args(std::env::args_os().skip(1));
        crate::telemetry::inherit(&mut command);
        let outcome = launch(&mut command, attempt)
            .inspect_err(|_| crate::telemetry::record(crate::telemetry::Kind::StartupError, None))?;
        if outcome.code != 0 {
            let kind = if outcome.ready {
                crate::telemetry::Kind::NativeExit(outcome.code)
            } else {
                crate::telemetry::Kind::GraphicsFailure(outcome.code)
            };
            crate::telemetry::record(
                kind,
                Some(outcome.adapter.clone().unwrap_or_else(|| attempt.mode.name().into())),
            );
        }
        Ok(outcome)
    });
    result.inspect_err(|error| {
        report::log(&format!("editor stopped: {error:#}"));
        show_error(&format!("{error:#}"));
    })
}

#[cfg(windows)]
fn show_error(reason: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IDYES, MB_ICONERROR, MB_YESNO, MessageBoxW};
    let log = report::log_path()
        .filter(|p| p.is_file())
        .map_or_else(String::new, |path| format!("\n\nLocal log: {}", path.display()));
    let summary = format!("Klad {} on Windows\n\n{reason}", crate::VERSION);
    let text = format!(
        "{summary}{log}\n\nOpen an email draft to {} with the error above? The log stays on your PC. You can also press Ctrl+C to copy this message.",
        klad_core::contact::SUPPORT
    );
    let wide: Vec<_> = text.encode_utf16().chain([0]).collect();
    let answer = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide.as_ptr(),
            windows_sys::w!("Klad"),
            MB_YESNO | MB_ICONERROR,
        )
    };
    if answer == IDYES {
        let link = klad_core::contact::mailto("Klad on Windows", &summary);
        let _ = crate::places::open_outside(&link);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DeviceType::*;
    use Mode::*;
    use PowerPreference::{HighPerformance, LowPower};

    #[test]
    fn only_one_backend_loads_at_a_time_and_never_opengl() {
        for (mode, expected) in [
            (Dx12, Backends::DX12),
            (Vulkan, Backends::VULKAN),
            (Software, Backends::DX12),
        ] {
            let setup = Attempt { mode, index: 0 }.setup(egui_wgpu::WgpuSetupCreateNew::without_display_handle());
            assert_eq!(setup.instance_descriptor.backends, expected);
            let select = setup.native_adapter_selector.unwrap();
            assert!(select(&[], None).is_err());
        }
    }

    #[test]
    fn hybrid_laptops_can_use_either_adapter_and_software_is_separate() {
        let ordered = |mode: Mode, preference| {
            let mut found: Vec<_> = [Cpu, IntegratedGpu, VirtualGpu, DiscreteGpu, Other]
                .into_iter()
                .filter_map(|kind| mode.rank(kind, preference).map(|rank| (rank, kind)))
                .collect();
            found.sort_by_key(|(rank, _)| *rank);
            found.into_iter().map(|(_, kind)| kind).collect::<Vec<_>>()
        };
        assert_eq!(
            ordered(Dx12, HighPerformance),
            [DiscreteGpu, IntegratedGpu, VirtualGpu, Other]
        );
        assert_eq!(
            ordered(Vulkan, LowPower),
            [IntegratedGpu, DiscreteGpu, VirtualGpu, Other]
        );
        assert_eq!(ordered(Software, HighPerformance), [Cpu]);
    }

    #[test]
    fn a_driver_crash_tries_the_next_adapter_then_vulkan_then_software() {
        let mut tried = Vec::new();
        try_graphics(Backends::all(), |attempt| {
            tried.push((attempt.mode, attempt.index));
            Ok(Outcome {
                code: if attempt.mode == Software { 0 } else { 0xc0000005 },
                count: if attempt.mode == Dx12 { 2 } else { 1 },
                ..Default::default()
            })
        })
        .unwrap();
        assert_eq!(tried, [(Dx12, 0), (Dx12, 1), (Vulkan, 0), (Software, 0)]);
    }

    #[test]
    fn success_stops_after_the_first_compatible_adapter() {
        let mut tried = Vec::new();
        try_graphics(Backends::PRIMARY, |attempt| {
            tried.push(attempt.mode);
            Ok(Outcome {
                ready: true,
                count: 2,
                ..Default::default()
            })
        })
        .unwrap();
        assert_eq!(tried, [Dx12]);
    }

    #[test]
    fn early_failures_and_missing_adapters_are_reported_with_the_exit_codes() {
        let error = try_graphics(Backends::PRIMARY, |attempt| {
            Ok(Outcome {
                code: if attempt.mode == Vulkan { 0xc0000005 } else { 1 },
                ..Default::default()
            })
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("Vulkan adapter 1 exited with 0xC0000005"));
        assert!(error.contains("Direct3D 12 software"));
        assert!(!error.contains("adapter 2"));
    }

    #[test]
    #[ignore = "child of the process boundary test"]
    fn editor_process() {
        let Some(attempt) = child().unwrap() else { return };
        writeln!(std::io::stdout()).unwrap();
        signal(Progress::Selected {
            adapter: "AMD Radeon".into(),
            count: 3,
        })
        .unwrap();
        if attempt.index == 1 {
            ready().unwrap();
        } else {
            failed("could not create device");
        }
        std::process::exit(101);
    }

    #[test]
    fn a_real_child_exiting_before_and_after_graphics_never_reopens_a_drawing() {
        let mut tried = Vec::new();
        let error = try_graphics(Backends::PRIMARY, |attempt| {
            tried.push((attempt.mode, attempt.index));
            let mut command = klad_core::process::command(std::env::current_exe()?);
            command.args([
                "--exact",
                "windows_graphics::tests::editor_process",
                "--nocapture",
                "--ignored",
            ]);
            let outcome = launch(&mut command, attempt)?;
            if attempt.index == 0 {
                assert_eq!(outcome.details.as_deref(), Some("could not create device"));
            }
            Ok(outcome)
        })
        .unwrap_err()
        .to_string();
        assert_eq!(tried, [(Dx12, 0), (Dx12, 1)]);
        assert!(
            error.contains("after graphics startup") && error.contains("AMD Radeon exited with 0x00000065"),
            "{error}"
        );
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "requires Windows with the Direct3D 12 software adapter"]
    fn warp_creates_the_editor_and_canvas_pipelines() {
        let setup = Attempt {
            mode: Software,
            index: 0,
        }
        .setup(egui_wgpu::WgpuSetupCreateNew::without_display_handle());
        let gpu = egui_kittest::wgpu::create_render_state(setup.into(), egui_wgpu::RendererOptions::PREDICTABLE);
        assert_eq!(gpu.adapter.get_info().device_type, Cpu);
        assert_eq!(gpu.adapter.get_info().backend, wgpu::Backend::Dx12);
        drop(crate::gpu::CanvasGpu::new(&gpu.device, gpu.target_format, (256, 256)));
    }
}
