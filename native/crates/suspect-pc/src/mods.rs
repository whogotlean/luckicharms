//! Native mods: every `.dll` and `.asi` in Darner's `mods` folders
//! ([`dirs_of`]: those a start without this program reads, and `mods` beside
//! this program) is loaded before the title starts. Ported from LarpCity's
//! and Darner's `apps/suspect/src/mods.rs`. `SUSPECT_NATIVE_NO_MODS=1` turns the folders off.
//!
//! A `winmm.dll` proxy beside `suspect-native.exe`, one folder up from this program,
//! is loaded by its full path before them ([`load_winmm`]).
//! `SUSPECT_NATIVE_HOST_NAME=<file name>` ([`host_name`]): the main module goes by that
//! name while all of this loads.
//!
//! The `.asi` files beside a plugin host ([`ASI_HOSTS`], ViceHook) are left
//! to that host, which loads them itself once it has loaded; if it fails to
//! load, they are loaded here as without it.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub(crate) mod file_reads;
pub(crate) mod host_name;

/// Plugin hosts that load the `.asi` files beside them themselves.
const ASI_HOSTS: &[&str] = &["vicehook.dll"];

/// What happened to one mod file in [`load_folders`].
#[derive(Debug, PartialEq, Eq)]
enum ModEvent {
    /// Loaded.
    Loaded(PathBuf),
    /// `LoadLibraryW` failed with this Windows error.
    Failed(PathBuf, u32),
    /// An `.asi` beside a plugin host that loaded: the host loads it. Loaded
    /// here as well, it would run twice, or fail with error 126 when it sorts
    /// before the host DLL it imports.
    LeftToHost { asi: PathBuf, host: PathBuf },
}

#[cfg(windows)]
fn load_library(path: &Path) -> Result<(), u32> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut std::ffi::c_void;
        fn GetLastError() -> u32;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: a NUL-terminated UTF-16 path; the module stays loaded for the process.
    let handle = unsafe { LoadLibraryW(wide.as_ptr()) };
    if handle.is_null() {
        // SAFETY: plain query of this thread's last error.
        Err(unsafe { GetLastError() })
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn load_library(_path: &Path) -> Result<(), u32> {
    Err(0)
}

fn has_ext(path: &Path, ext: &str) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

fn file_stem(path: &Path) -> String {
    path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Loads the mods of `folders` (each one's `.dll` and `.asi` files, the
/// folders in search order) with `load`, by file name within a folder, a file
/// name already seen in an earlier folder skipped, and tells `event` what
/// happened to each. In a folder with a plugin host, the `.asi` files wait
/// for the host's result: left to the host once it has loaded, else loaded
/// after it, as without a host.
fn load_folders(folders: Vec<Vec<PathBuf>>, mut load: impl FnMut(&Path) -> Result<(), u32>, mut event: impl FnMut(ModEvent)) {
    let lower = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase());
    let mut seen: HashSet<String> = HashSet::new();
    let mut load_one = |path: PathBuf, event: &mut dyn FnMut(ModEvent)| -> bool {
        match load(&path) {
            Ok(()) => {
                event(ModEvent::Loaded(path));
                true
            }
            Err(code) => {
                event(ModEvent::Failed(path, code));
                false
            }
        }
    };
    for mut files in folders {
        files.sort();
        let host = files
            .iter()
            .find(|p| lower(p).is_some_and(|n| ASI_HOSTS.contains(&n.as_str()) && !seen.contains(&n)))
            .cloned();
        let mut waiting: Vec<PathBuf> = Vec::new();
        let mut host_loaded = false;
        for path in files {
            let Some(name) = lower(&path) else { continue };
            if !seen.insert(name) {
                continue;
            }
            if host.is_some() && has_ext(&path, "asi") {
                waiting.push(path);
            } else if host.as_ref() == Some(&path) {
                host_loaded = load_one(path, &mut event);
            } else {
                load_one(path, &mut event);
            }
        }
        for asi in waiting {
            match &host {
                Some(host) if host_loaded => event(ModEvent::LeftToHost { asi, host: host.clone() }),
                _ => {
                    load_one(asi, &mut event);
                }
            }
        }
    }
}

/// The folder of this program's parts beside `suspect-native.exe` (`apps/suspect/src/native.rs`).
const NATIVE: &str = "native";

/// The folder `suspect-native.exe` is in: the one above `program`, this program's, if that is called [`NATIVE`]; else this program stands where it would.
fn suspects(program: &Path) -> Option<&Path> {
    if program.file_name().is_some_and(|name| name.eq_ignore_ascii_case(NATIVE)) { program.parent() } else { Some(program) }
}

/// The folder `suspect-native.exe` is in.
pub(crate) fn suspects_folder() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    suspects(exe.parent()?).map(Path::to_owned)
}

/// Where another maker's MFG Unlocker for the RTX 20 and 30 is looked for: `named` (`SUSPECT_NATIVE_MFG_UNLOCKER_DLL`) alone if that is set; else the folders `mfg`
/// and `mfg-unlocker` in Darner's own folder `home`, beside `suspect-native.exe` (`program`) and above it, and `winmm.dll` beside it. (Darner's `mods.rs`.)
fn unlocker_places(named: Option<PathBuf>, home: Option<&Path>, program: Option<&Path>) -> Vec<PathBuf> {
    if let Some(named) = named {
        return vec![named];
    }
    let folders = [home, program, program.and_then(Path::parent)].into_iter().flatten().flat_map(|f| [f.join("mfg"), f.join("mfg-unlocker")]);
    folders.flat_map(|f| [f.join("winmm.dll"), f.join("MFGUnlocker.dll")]).chain(program.map(|p| p.join("winmm.dll"))).collect()
}

/// That library, if the player has it.
pub(crate) fn unlocker() -> Option<PathBuf> {
    let of = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = of("SUSPECT_NATIVE_HOME").or_else(|| Some(of("LOCALAPPDATA")?.join("suspect-native")));
    unlocker_places(of("SUSPECT_NATIVE_MFG_UNLOCKER_DLL"), home.as_deref(), suspects_folder().as_deref()).into_iter().find(|file| file.is_file())
}

static UNLOCKER: AtomicBool = AtomicBool::new(false);

pub(crate) fn unlocker_loaded() -> bool {
    UNLOCKER.load(Relaxed)
}

/// Loads it. It has to be there before Streamline, and without Streamline it lets no frame generation through.
pub(crate) fn load_unlocker(dll: &Path) {
    match load_library(dll) {
        Ok(()) => {
            UNLOCKER.store(true, Relaxed);
            tracing::info!(path = %dll.display(), "mods: the MFG Unlocker is loaded");
            tracing::warn!("mods: on an RTX 20 or 30 DLSS's upscaler often fails beside it (0xBAD00004); frame generation by Streamline does not need that one");
        }
        Err(code) => tracing::warn!(path = %dll.display(), error = code, "mods: the MFG Unlocker did not load"),
    }
}

/// The folders mods are read from, in order, each once: `named` (`SUSPECT_NATIVE_MODS_DIR`); those Darner reads (`mods` in the folder above `suspect-native.exe`'s,
/// beside it, and in `%LOCALAPPDATA%\suspect`, that one only while no folder is named: it is another install's); and `mods` beside this program, whose folder is `program`.
fn dirs_of(named: Option<PathBuf>, program: Option<&Path>, local: Option<&Path>) -> Vec<PathBuf> {
    let suspect = program.and_then(suspects);
    let beside = [suspect.and_then(Path::parent), suspect].into_iter().flatten().map(|dir| dir.join("mods"));
    let local = local.filter(|_| named.is_none()).map(|dir| dir.join("suspect-native").join("mods"));
    let mut dirs: Vec<PathBuf> = Vec::new();
    for dir in named.into_iter().chain(beside).chain(local).chain(program.map(|dir| dir.join("mods"))) {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

/// Loads a `winmm.dll` that lies beside `suspect-native.exe`, if this program runs from the folder below it. (One beside this program is Windows' to load.)
fn load_winmm(program: &Path) {
    let Some(proxy) = suspects(program).filter(|&dir| dir != program).map(|dir| dir.join("winmm.dll")) else { return };
    if !proxy.is_file() || program.join("winmm.dll").is_file() {
        return;
    }
    match load_library(&proxy) {
        Ok(()) => tracing::info!(path = %proxy.display(), "mods: the winmm.dll beside suspect-native.exe is loaded"),
        Err(code) => tracing::warn!(path = %proxy.display(), error = code, "mods: the winmm.dll beside suspect-native.exe did not load"),
    }
}

/// Loads a `winmm.dll` proxy, then the `.dll` and `.asi` mods ([`dirs_of`], [`load_folders`]), the mods unless `SUSPECT_NATIVE_NO_MODS=1`.
pub fn load_mods() {
    let program = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_owned()));
    let folder = |variable: &str| std::env::var_os(variable).filter(|value| !value.is_empty()).map(PathBuf::from);
    let suspects = program.as_deref().and_then(suspects).map(Path::to_owned);
    let _name = host_name::apply(suspects.as_deref());
    if let Some(program) = &program {
        load_winmm(program);
    }
    if std::env::var("SUSPECT_NATIVE_NO_MODS").is_ok_and(|v| v.trim() == "1") {
        tracing::info!("mods: off (SUSPECT_NATIVE_NO_MODS=1)");
        return;
    }
    let dirs = dirs_of(folder("SUSPECT_NATIVE_MODS_DIR"), program.as_deref(), folder("LOCALAPPDATA").as_deref());
    let there: Vec<String> = dirs.iter().filter(|dir| dir.is_dir()).map(|dir| dir.display().to_string()).collect();
    tracing::info!("mods: folders read: {}", if there.is_empty() { "none is there".to_owned() } else { there.join(", ") });
    // (Files a mod names without a folder are beside `suspect-native.exe` too, where a start without this program looks for them. Nothing of ours is named so.)
    if let Some(suspects) = suspects.filter(|_| !there.is_empty())
        && let Err(e) = std::env::set_current_dir(&suspects)
    {
        tracing::warn!("mods: {} cannot be the current folder: {e}", suspects.display());
    }
    let folders: Vec<Vec<PathBuf>> = dirs
        .iter()
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && (has_ext(p, "dll") || has_ext(p, "asi")))
                .collect()
        })
        .collect();
    load_folders(folders, load_library, |event| match event {
        ModEvent::Loaded(dll) => {
            let name = file_stem(&dll);
            tracing::info!(mod_name = %name, path = %dll.display(), "mod loaded");
        }
        ModEvent::Failed(dll, code) => {
            let name = file_stem(&dll);
            tracing::warn!(mod_name = %name, path = %dll.display(), error = code, "mod failed to load");
        }
        ModEvent::LeftToHost { asi, host } => {
            let name = file_stem(&asi);
            tracing::info!(mod_name = %name, path = %asi.display(), host = %host.display(), "mod left to its plugin host");
        }
    });
    file_reads::look();
}

#[cfg(test)]
mod tests {
    use super::{ModEvent, dirs_of, load_folders, unlocker_places};
    use std::path::{Path, PathBuf};

    #[test]
    fn the_folders_are_suspects_wherever_this_program_lies() {
        let local = Path::new("L");
        let below = dirs_of(None, Some(Path::new("root/bin/native")), Some(local));
        assert_eq!(below, ["root/mods", "root/bin/mods", "L/suspect-native/mods", "root/bin/native/mods"].map(PathBuf::from));
        // Where `suspect-native.exe` would be: beside it is its own, once. With a folder named, the one of Darner's own install is not read.
        let beside = dirs_of(Some("mine".into()), Some(Path::new("root/bin")), Some(local));
        assert_eq!(beside, ["mine", "root/mods", "root/bin/mods"].map(PathBuf::from));
        assert!(dirs_of(None, None, None).is_empty());
    }

    /// In a process of its own, as the variables, the current folder and what is loaded are the whole process': a library of Windows under other
    /// names is the mods, and the log says what became of them, as it does for the player.
    #[test]
    fn the_variables_say_which_mods_are_loaded() {
        const ROOT: &str = "SUSPECT_NATIVE_TEST_MODS_ROOT";
        if std::env::var_os(ROOT).is_some() {
            suspect_core::logging::init();
            super::load_mods();
            suspect_core::logging::write_at_once();
            return;
        }
        let root = std::env::temp_dir().join(format!("suspect-mods-test-{}", std::process::id()));
        let (named, local) = (root.join("named"), root.join("local"));
        let others = local.join("suspect-native").join("mods");
        let library = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32").join("version.dll");
        for (folder, name) in [(&named, "probe_named.dll"), (&others, "probe_others.dll")] {
            std::fs::create_dir_all(folder).unwrap();
            std::fs::copy(&library, folder.join(name)).unwrap();
        }
        std::fs::write(named.join("probe_broken.asi"), "no library").unwrap();
        let log = root.join("run.log");
        let start = |named: Option<&Path>, off: bool| {
            let mut run = std::process::Command::new(std::env::current_exe().unwrap());
            run.args(["--exact", "mods::tests::the_variables_say_which_mods_are_loaded"]).env(ROOT, &root).env("LOCALAPPDATA", &local).env("SUSPECT_NATIVE_LOG_FILE", &log);
            for variable in ["SUSPECT_NATIVE_MODS_DIR", "SUSPECT_NATIVE_NO_MODS", "SUSPECT_NATIVE_HOST_NAME", "SUSPECT_NATIVE_LOG", "RUST_LOG"] {
                run.env_remove(variable);
            }
            run.envs(named.map(|dir| ("SUSPECT_NATIVE_MODS_DIR", dir))).envs(off.then_some(("SUSPECT_NATIVE_NO_MODS", "1")));
            let ended = run.output().unwrap();
            assert!(ended.status.success(), "{}", String::from_utf8_lossy(&ended.stdout));
            std::fs::read_to_string(&log).unwrap()
        };
        let loaded = |log: &str, name: &str| log.contains(&format!("INFO suspect_pc::mods: mod loaded mod_name={name} path="));
        let said = start(Some(&named), false);
        assert!(loaded(&said, "probe_named") && !said.contains("probe_others"), "{said}");
        let failed = said.lines().find(|line| line.contains(" WARN suspect_pc::mods: mod failed to load mod_name=probe_broken path=")).unwrap();
        assert!(failed.ends_with(r"named\probe_broken.asi error=193"), "{failed}");
        let said = start(None, false);
        assert!(loaded(&said, "probe_others") && !said.contains("probe_named"), "{said}");
        let said = start(Some(&named), true);
        assert!(said.contains("mods: off (SUSPECT_NATIVE_NO_MODS=1)") && !said.contains("probe_"), "{said}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_unlocker_is_where_suspect_looks_for_it() {
        let all = unlocker_places(None, Some(Path::new("H")), Some(Path::new("root/bin")));
        let first = ["H/mfg/winmm.dll", "H/mfg/MFGUnlocker.dll", "H/mfg-unlocker/winmm.dll", "H/mfg-unlocker/MFGUnlocker.dll", "root/bin/mfg/winmm.dll"];
        assert_eq!(all[..5], first.map(PathBuf::from));
        assert!(all.contains(&PathBuf::from("root/mfg-unlocker/winmm.dll")));
        assert_eq!(all.last(), Some(&PathBuf::from("root/bin/winmm.dll")));
        assert_eq!(unlocker_places(Some("mine.dll".into()), Some(Path::new("H")), None), [PathBuf::from("mine.dll")]);
    }

    fn run(folders: Vec<Vec<&str>>, fail: &[&str]) -> Vec<ModEvent> {
        let folders = folders.into_iter().map(|f| f.into_iter().map(PathBuf::from).collect()).collect();
        let mut events = Vec::new();
        load_folders(
            folders,
            |p| if fail.iter().any(|f| p.ends_with(f)) { Err(126) } else { Ok(()) },
            |e| events.push(e),
        );
        events
    }

    #[test]
    fn loads_dlls_and_asis_and_skips_duplicate_names() {
        let events = run(vec![vec!["a/menu.dll", "a/trainer.asi"], vec!["b/MENU.dll", "b/other.dll"]], &[]);
        assert_eq!(
            events,
            vec![
                ModEvent::Loaded("a/menu.dll".into()),
                ModEvent::Loaded("a/trainer.asi".into()),
                ModEvent::Loaded("b/other.dll".into()),
            ]
        );
    }

    #[test]
    fn asis_beside_vicehook_are_left_to_it_unless_it_fails() {
        let events = run(vec![vec!["m/x.asi", "m/ViceHook.dll"]], &[]);
        assert_eq!(
            events,
            vec![
                ModEvent::Loaded("m/ViceHook.dll".into()),
                ModEvent::LeftToHost { asi: "m/x.asi".into(), host: "m/ViceHook.dll".into() },
            ]
        );
        let events = run(vec![vec!["m/x.asi", "m/ViceHook.dll"]], &["ViceHook.dll"]);
        assert_eq!(
            events,
            vec![ModEvent::Failed("m/ViceHook.dll".into(), 126), ModEvent::Loaded("m/x.asi".into())]
        );
    }
}
