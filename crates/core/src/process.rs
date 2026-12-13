use std::ffi::OsStr;
use std::process::Command;

pub const NO_WINDOW: u32 = 0x0800_0000;

pub fn command(program: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, NO_WINDOW);
    command
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    fn rust_files(dir: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .flat_map(|path| match path.is_dir() {
                true => rust_files(&path),
                false => path
                    .extension()
                    .is_some_and(|e| e == "rs")
                    .then_some(path)
                    .into_iter()
                    .collect(),
            })
            .collect()
    }

    #[test]
    fn every_program_klad_starts_goes_through_command_so_windows_opens_no_console() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let test_only = [
            "drag_time.rs",
            "edit_tests.rs",
            "inventory.rs",
            "journeys.rs",
            "monkey.rs",
            "sizes.rs",
            "sweep.rs",
            "testkit.rs",
            "ui_tests.rs",
            "process.rs",
        ];
        let live: Vec<(PathBuf, String)> = ["core/src", "app/src", "cli/src"]
            .iter()
            .flat_map(|dir| rust_files(&crates.join(dir)))
            .filter(|path| !test_only.iter().any(|name| path.ends_with(name)))
            .map(|path| {
                let text = std::fs::read_to_string(&path).unwrap();
                let live = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default().to_string();
                (path, live)
            })
            .collect();
        let plain: Vec<String> = live
            .iter()
            .flat_map(|(path, text)| {
                text.lines()
                    .enumerate()
                    .filter(|(_, line)| line.contains("Command::new("))
                    .map(|(at, _)| format!("{}:{}", path.display(), at + 1))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            plain.is_empty(),
            "start these with klad_core::process::command, or Windows opens a console window for each: {plain:#?}"
        );
        let quiet = live
            .iter()
            .map(|(_, text)| text.matches("command(").count())
            .sum::<usize>();
        assert!(
            quiet >= 12,
            "the scan reads the code that starts programs ({quiet} found)"
        );
    }
}
