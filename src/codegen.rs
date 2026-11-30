// Native backend (`kova build`): KIR → machine code with Cranelift → `main.o`,
// with the runtime's texts as data (`runtime_texts`), then Kova's own linker (src/link.rs) glues
// it and the runtime (in Rust, `Target::runtime`) into an executable: no C compiler anywhere.
//
// Each KIR local becomes a Cranelift `Variable`; each KIR block, a Cranelift block.

use std::collections::HashMap;
use std::path::Path;

use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
use cranelift_codegen::ir::types::{F64, I32, I64};
use cranelift_codegen::ir::{AbiParam, ArgumentPurpose, Block, BlockArg, FuncRef, GlobalValue, InstBuilder, InstructionData, MemFlagsData, Signature, StackSlotData, StackSlotKind, TrapCode, Value};
use cranelift_codegen::isa::{CallConv, TargetFrontendConfig};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{DataDescription, DataId, FuncId, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};

use crate::kir::*;
use crate::locale::{self, t};

/// A system `kova build` makes executables for with its own linker, from any machine (PLAN Part 4
/// "Cross-compilation"): `--target linux`, `windows`, `mac`, `linux-arm`, `mac-intel`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    /// Linux on x86-64.
    Linux,
    /// Windows on x86-64.
    Windows,
    /// Every Mac: one file holding the arm64 and the x86-64 executables, macOS runs the one it needs.
    Mac,
    /// Linux on arm64 (a Raspberry Pi, servers).
    LinuxArm,
    /// Windows on arm64 (Surface and other Snapdragon PCs).
    WindowsArm,
    /// macOS on arm64 (Apple's own processors).
    MacArm,
    /// macOS on x86-64 (the Macs before 2020).
    MacIntel,
    /// A web page: one `.html` file holding a WebAssembly module (src/wasm.rs).
    Web,
    /// An Android app: one `.apk` file holding the arm64 and x86-64 libraries (src/android.rs).
    Android,
    /// The two halves of an Android app.
    AndroidArm,
    AndroidIntel,
    /// An iPhone or iPad app for Xcode's simulator on an Apple-silicon Mac: a `.app` folder (src/ios.rs).
    IosSimulator,
    /// The same app for a real iPhone: signed afterwards with the developer's certificate (`kova sign`).
    Ios,
}

/// The systems an `extern` may name a library for (`windows "winsqlite3"`).
pub const SYSTEMS: [&str; 5] = ["linux", "mac", "windows", "android", "ios"];

impl Target {
    /// Its system in `SYSTEMS`.
    pub fn system(self) -> &'static str {
        self.name().split('-').next().unwrap()
    }

    pub const NAMES: [(&str, Target); 13] = [
        ("linux", Target::Linux),
        ("windows", Target::Windows),
        ("mac", Target::Mac),
        ("linux-arm", Target::LinuxArm),
        ("windows-arm", Target::WindowsArm),
        ("mac-arm", Target::MacArm),
        ("mac-intel", Target::MacIntel),
        ("web", Target::Web),
        ("android", Target::Android),
        ("android-arm", Target::AndroidArm),
        ("android-intel", Target::AndroidIntel),
        ("ios-simulator", Target::IosSimulator),
        ("ios", Target::Ios),
    ];

    pub fn named(name: &str) -> Option<Target> {
        Target::NAMES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
    }

    pub fn name(self) -> &'static str {
        Target::NAMES.iter().find(|(_, t)| *t == self).unwrap().0
    }

    /// This very machine: on a Mac, only its own half (`kova run` starts the program at once).
    pub fn native() -> Option<Target> {
        match Target::host()? {
            Target::Mac if cfg!(target_arch = "aarch64") => Some(Target::MacArm),
            Target::Mac => Some(Target::MacIntel),
            t => Some(t),
        }
    }

    /// What `kova build` really makes for it: every Mac, unless this `kova` has only one half.
    pub fn made(self) -> Target {
        match (self, Target::MacIntel.runtime().is_empty(), Target::MacArm.runtime().is_empty()) {
            (Target::Mac, true, false) => Target::MacArm,
            (Target::Mac, false, true) => Target::MacIntel,
            (t, ..) => t,
        }
    }

    /// The machine `kova` runs on, if it is one of them; on a Mac, every Mac (user, 2026-10-23: the
    /// executable can be given to anyone).
    pub fn host() -> Option<Target> {
        if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            Some(Target::Linux)
        } else if cfg!(all(windows, target_arch = "x86_64")) {
            Some(Target::Windows)
        } else if cfg!(target_os = "macos") {
            Some(Target::Mac)
        } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
            Some(Target::LinuxArm)
        } else if cfg!(all(windows, target_arch = "aarch64")) {
            Some(Target::WindowsArm)
        } else {
            None
        }
    }

    /// Its name in `kova build`'s report.
    pub fn title(self) -> &'static str {
        match self {
            Target::Linux => "Linux",
            Target::Windows => "Windows",
            Target::Mac => "Mac",
            Target::LinuxArm => "Linux arm",
            Target::WindowsArm => "Windows arm",
            Target::MacArm => "Mac arm",
            Target::MacIntel => "Mac Intel",
            Target::Web => "Web",
            Target::Android => "Android",
            Target::AndroidArm => "Android arm",
            Target::AndroidIntel => "Android Intel",
            Target::IosSimulator => "iOS Simulator",
            Target::Ios => "iOS",
        }
    }

    /// The end of its executables' names.
    pub fn suffix(self) -> &'static str {
        match self {
            Target::Windows | Target::WindowsArm => ".exe",
            Target::Web => ".html",
            Target::Android | Target::AndroidArm | Target::AndroidIntel => ".apk",
            Target::IosSimulator | Target::Ios => ".app",
            _ => "",
        }
    }

    /// What Cranelift and Rust call it (the first one: the one to install, see build.rs).
    fn triple(self) -> &'static str {
        match self {
            Target::Linux => "x86_64-unknown-linux-gnu",
            Target::Windows => "x86_64-pc-windows-msvc",
            // The simulator runs macOS's own code (same processor, same libSystem): only the load
            // commands of the file say it is iOS's.
            Target::Mac | Target::MacArm | Target::IosSimulator | Target::Ios => "aarch64-apple-darwin",
            Target::LinuxArm => "aarch64-unknown-linux-gnu",
            Target::WindowsArm => "aarch64-pc-windows-msvc",
            Target::MacIntel => "x86_64-apple-darwin",
            Target::Web => "wasm32-unknown-unknown",
            Target::Android | Target::AndroidArm => "aarch64-unknown-linux-gnu",
            Target::AndroidIntel => "x86_64-unknown-linux-gnu",
        }
    }

    /// Its runtime, built by build.rs (empty if Rust's library for it was not installed).
    fn runtime(self) -> &'static [u8] {
        match self {
            Target::Linux => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-linux.a")),
            Target::Windows => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-windows.a")),
            Target::Mac | Target::MacArm => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-mac-arm.a")),
            Target::IosSimulator | Target::Ios => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-ios-sim.a")),
            Target::LinuxArm => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-linux-arm.a")),
            Target::WindowsArm => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-windows-arm.a")),
            Target::MacIntel => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-mac-intel.a")),
            Target::Web => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-web.wasm")),
            Target::Android | Target::AndroidArm => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-android-arm.a")),
            Target::AndroidIntel => include_bytes!(concat!(env!("OUT_DIR"), "/runtime-android-x86.a")),
        }
    }
}

/// `lang` = the language forced by the `header`; otherwise the executable picks it at launch.
/// `target`: the system to make it for (the machine's own if none is given).
pub fn build(p: &Program, files: &[String], output: &str, lang: Option<usize>, target: Option<Target>) -> Result<(), String> {
    let p = &crate::inline::inlined(p);
    if std::env::var("KOVA_KIR").is_ok() {
        eprint!("{}", p.dump());
    }
    let Some(target) = target.or(Target::host()) else { return Err(t!("unknown_system")) };
    let name = Path::new(output).file_name().map_or("program".into(), |n| n.to_string_lossy().into_owned());
    if target == Target::Web {
        let runtime = target.runtime();
        if runtime.is_empty() {
            return Err(t!("no_runtime", target = target.name(), triple = target.triple()));
        }
        // `-o x.wasm`: the module alone, for a page of one's own.
        let module = crate::wasm::module(p, files, lang, runtime)?;
        let title = name.trim_end_matches(".html");
        let made = if name.ends_with(".wasm") { module } else { crate::wasm::page(&module, title) };
        return std::fs::write(output, made).map_err(|e| e.to_string());
    }
    if matches!(target, Target::Android | Target::AndroidArm | Target::AndroidIntel) {
        let halves: &[Target] = match target {
            Target::Android => &[Target::AndroidArm, Target::AndroidIntel],
            t => vec![t].leak(),
        };
        let mut libraries = vec![];
        for &half in halves {
            libraries.push((crate::android::abi(half == Target::AndroidArm), executable(p, files, &name, lang, half)?));
        }
        let icon = p.icon.as_ref().map(|i| crate::icon::sized(&i.png, 192).unwrap_or_else(|| i.png.clone()));
        let app = crate::android::apk(&p.title, &libraries, icon.as_deref())?;
        return std::fs::write(output, app).map_err(|e| e.to_string());
    }
    if matches!(target, Target::IosSimulator | Target::Ios) {
        let stem = name.trim_end_matches(".app");
        return crate::ios::app(output, stem, &p.title, &executable(p, files, stem, lang, target)?, target == Target::Ios);
    }
    write_executable(output, &executable(p, files, &name, lang, target)?)
}

fn executable(p: &Program, files: &[String], name: &str, lang: Option<usize>, target: Target) -> Result<Vec<u8>, String> {
    if target == Target::Mac {
        // One half missing (its Rust library was not installed when kova was built): the other
        // half alone, said in one line, rather than nothing.
        let made = target.made();
        if made != Target::Mac {
            let missing = if made == Target::MacArm { Target::MacIntel } else { Target::MacArm };
            eprintln!("{}", t!("mac_one_half", made = made.title(), missing = missing.title(), triple = missing.triple()));
            return executable(p, files, name, lang, made);
        }
        let intel = executable(p, files, name, lang, Target::MacIntel)?;
        return Ok(crate::link::fat(&[(0x0100_0007, 3, &intel), (0x0100_000C, 0, &executable(p, files, name, lang, Target::MacArm)?)]));
    }
    let runtime = target.runtime();
    if runtime.is_empty() {
        return Err(t!("no_runtime", target = target.name(), triple = target.triple()));
    }
    // Windows on arm64: Cranelift cannot write its addresses in Microsoft's object format, so the
    // program's object is Linux's; arm64 Windows and Linux call functions the same way.
    let windows_arm = target == Target::WindowsArm;
    let triple = if windows_arm { "aarch64-unknown-linux-gnu" } else { target.triple() };
    let object = make_object(p, files, lang, triple.parse().unwrap(), windows_arm, target.system()).map_err(|e| t!("codegen_failed", error = e))?;
    // Kova's own linker: no `cc`, nor Microsoft's or Apple's linker (src/link.rs).
    let exe = match target {
        Target::Linux => crate::link::elf(&object, runtime, false),
        Target::LinuxArm => crate::link::elf(&object, runtime, true),
        Target::Windows => crate::link::pe(&object, runtime, false, &icon_images(p)),
        Target::WindowsArm => crate::link::pe(&object, runtime, true, &icon_images(p)),
        Target::Mac | Target::MacArm => crate::link::macho(&object, runtime, name, true, 0),
        Target::MacIntel => crate::link::macho(&object, runtime, name, false, 0),
        Target::IosSimulator => crate::link::macho(&object, runtime, name, true, 7),
        Target::Ios => crate::link::macho(&object, runtime, name, true, 2),
        Target::AndroidArm => crate::link::library(&object, runtime, true, "Java_dev_kova_Main_call"),
        Target::AndroidIntel => crate::link::library(&object, runtime, false, "Java_dev_kova_Main_call"),
        Target::Web | Target::Android => unreachable!("made by `build`"),
    };
    exe.map_err(|e| t!("codegen_failed", error = e))
}

/// The images of a Windows executable's icon: a .ico's own, else the PNG.
fn icon_images(p: &Program) -> Vec<(u32, u32, u16, &[u8])> {
    let Some(icon) = &p.icon else { return vec![] };
    crate::icon::ico_images(&icon.original).unwrap_or_else(|| {
        let (w, h) = crate::icon::side(&icon.png);
        vec![(w, h, 32, &icon.png)]
    })
}

/// The executable, which may be run.
fn write_executable(output: &str, exe: &[u8]) -> Result<(), String> {
    let _ = std::fs::remove_file(output); // a running one cannot be written over
    std::fs::write(output, exe).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(output, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The C runtime functions called by the generated code.
/// How many `StrOp`s the runtime has (`str_op` numbers them).
const STR_OPS: usize = 142;

struct Runtime {
    print: FuncId,
    fault: FuncId,
    write_text: FuncId,
    write_label: FuncId,
    write_value: FuncId,
    fail: FuncId,
    exit: FuncId,
    /// `kova_str_new`, `kova_str_free`, then one per `StrOp` (in `str_op` order).
    str_new: FuncId,
    str_free: FuncId,
    /// `kova_show_int`… (in `Show` order): given by address to `kova_print` and the others, so
    /// that only the ones a program uses are linked (no Float formatting to print a String).
    shows: [FuncId; 6],
    str_ops: [FuncId; STR_OPS],
    lists: [FuncId; 10],
    math: FuncId,
}

/// The runtime functions for Lists (`kova_list_*` in `runtime/kova.rs`):
/// (name, number of arguments, number of results), in the order of the `L_*` numbers.
const LIST_FUNCTIONS: [(&str, usize, usize); 10] = [
    ("kova_list_new", 1, 1),
    ("kova_list_length", 1, 1),
    ("kova_list_check", 4, 0),
    ("kova_list_load", 3, 1),
    ("kova_list_store", 4, 0),
    ("kova_list_grow", 1, 1),
    ("kova_list_remove", 2, 0),
    ("kova_list_free", 1, 0),
    ("kova_list_index", 1, 1),
    ("kova_list_set_index", 2, 0),
];
const L_NEW: usize = 0;
#[allow(dead_code)] // read directly, the table keeps its place
const L_LENGTH: usize = 1;
const L_CHECK: usize = 2;
const L_STORE: usize = 4;
const L_GROW: usize = 5;
const L_REMOVE: usize = 6;
const L_FREE: usize = 7;
const L_INDEX: usize = 8;
const L_SET_INDEX: usize = 9;

/// The runtime function of a String operation, and its number of arguments.
pub fn str_op(op: StrOp) -> (usize, &'static str, usize) {
    match op {
        StrOp::Concat => (0, "kova_str_concat", 2),
        StrOp::Eq => (1, "kova_str_eq", 2),
        StrOp::Length => (2, "kova_str_length", 1),
        StrOp::Clone => (3, "kova_str_clone", 1),
        // The value and its `Show`.
        StrOp::Format(_) => (4, "kova_str_format", 2),
        StrOp::IsInt => (5, "kova_str_is_int", 1),
        StrOp::ToInt => (6, "kova_str_to_int", 1),
        StrOp::ReadFile => (7, "kova_read_file", 1),
        StrOp::ReadLine => (8, "kova_read_line", 0),
        StrOp::Less => (9, "kova_str_less", 2),
        StrOp::Trim => (10, "kova_str_trim", 1),
        StrOp::Contains => (11, "kova_str_contains", 2),
        StrOp::StartsWith => (12, "kova_str_starts_with", 2),
        StrOp::EndsWith => (13, "kova_str_ends_with", 2),
        StrOp::Replace => (14, "kova_str_replace", 3),
        StrOp::Split => (15, "kova_str_split", 2),
        StrOp::Words => (16, "kova_str_words", 1),
        StrOp::Chars => (17, "kova_str_chars", 1),
        StrOp::Args => (18, "kova_args", 0),
        StrOp::BigAdd => (19, "kova_big_add", 2),
        StrOp::BigSub => (20, "kova_big_sub", 2),
        StrOp::BigMul => (21, "kova_big_mul", 2),
        StrOp::BigDiv => (22, "kova_big_div", 2),
        StrOp::BigRem => (23, "kova_big_rem", 2),
        StrOp::BigLess => (24, "kova_big_less", 2),
        StrOp::Hash => (25, "kova_str_hash", 1),
        StrOp::WriteFile => (26, "kova_write_file", 2),
        StrOp::AppendFile => (27, "kova_append_file", 2),
        StrOp::MakeDir => (28, "kova_make_dir", 1),
        StrOp::RemoveFile => (29, "kova_remove_file", 1),
        StrOp::ListDir => (30, "kova_list_dir", 1),
        StrOp::Exists => (31, "kova_exists", 1),
        StrOp::ToUpper => (32, "kova_str_to_upper", 1),
        StrOp::ToLower => (33, "kova_str_to_lower", 1),
        StrOp::Find => (34, "kova_str_find", 2),
        StrOp::Slice => (35, "kova_str_slice", 3),
        StrOp::Repeat => (36, "kova_str_repeat", 2),
        StrOp::Join => (37, "kova_str_join", 2),
        StrOp::IsFloat => (38, "kova_str_is_float", 1),
        StrOp::ToFloat => (39, "kova_str_to_float", 1),
        StrOp::Now => (40, "kova_now", 0),
        StrOp::Sleep => (41, "kova_sleep", 1),
        StrOp::Random => (42, "kova_random", 2),
        StrOp::LocalNow => (43, "kova_local_now", 0),
        StrOp::ToDate => (44, "kova_str_to_date", 1),
        StrOp::ToDateTime => (45, "kova_str_to_datetime", 1),
        StrOp::Web => (46, "kova_web", 7),
        StrOp::JsonParse => (47, "kova_json_parse", 1),
        StrOp::JsonQuote => (48, "kova_json_quote", 1),
        StrOp::Listen => (49, "kova_listen", 4),
        StrOp::Accept => (50, "kova_accept", 1),
        StrOp::Reply => (51, "kova_reply", 6),
        StrOp::UrlPath => (52, "kova_url_path", 1),
        StrOp::UrlQuery => (53, "kova_url_query", 2),
        StrOp::StatusText => (54, "kova_status_text", 1),
        StrOp::FileToServe => (55, "kova_file_to_serve", 1),
        StrOp::Workers => (56, "kova_workers", 3),
        StrOp::Parallel => (57, "kova_parallel", 4),
        StrOp::Next => (58, "kova_next", 1),
        StrOp::CopyFile => (59, "kova_copy_file", 2),
        StrOp::MoveFile => (60, "kova_move_file", 2),
        StrOp::FileSize => (61, "kova_file_size", 1),
        StrOp::Modified => (62, "kova_modified", 1),
        StrOp::IsFolder => (63, "kova_is_folder", 1),
        StrOp::Matching => (64, "kova_matching", 1),
        StrOp::Env => (65, "kova_env", 1),
        StrOp::Run => (66, "kova_run", 2),
        StrOp::Wrap => (67, "kova_str_wrap", 2),
        StrOp::Matches => (68, "kova_str_matches", 2),
        StrOp::AllMatches => (69, "kova_str_find_all", 2),
        StrOp::ReplaceMatches => (70, "kova_str_replace_all", 3),
        StrOp::Groups => (71, "kova_str_groups", 2),
        StrOp::CsvRead => (72, "kova_csv_read", 2),
        StrOp::CsvWrite => (73, "kova_csv_write", 3),
        StrOp::Mean => (74, "kova_list_mean", 2),
        StrOp::Median => (75, "kova_list_median", 2),
        StrOp::Lines => (104, "kova_str_lines", 1),
        StrOp::Fixed => (105, "kova_float_fixed", 2),
        StrOp::RoundTo => (106, "kova_float_round_to", 2),
        StrOp::UiDraw => (107, "kova_ui_draw", 1),
        StrOp::UiDrawn => (108, "kova_ui_drawn", 0),
        StrOp::UiAct => (109, "kova_ui_act", 1),
        StrOp::UiRoom => (110, "kova_ui_room", 1),
        StrOp::UiPlace => (111, "kova_ui_place", 4),
        StrOp::Reversed => (112, "kova_str_reversed", 1),
        StrOp::ToBool => (113, "kova_str_to_bool", 1),
        StrOp::ToBigInt => (114, "kova_str_to_bigint", 1),
        StrOp::Padded => (115, "kova_str_padded", 3),
        StrOp::PaddedLeft => (116, "kova_str_padded_left", 3),
        StrOp::ReadBytes => (117, "kova_read_bytes", 1),
        StrOp::WriteBytes => (118, "kova_write_bytes", 3),
        StrOp::NotBytes => (119, "kova_not_bytes", 1),
        StrOp::BytesText => (120, "kova_bytes_text", 2),
        StrOp::TextBytes => (121, "kova_text_bytes", 2),
        StrOp::PipeNew => (122, "kova_pipe_new", 2),
        StrOp::PipeRetain => (123, "kova_pipe_retain", 1),
        StrOp::PipeRelease => (124, "kova_pipe_release", 1),
        StrOp::PipePut => (125, "kova_pipe_put", 4),
        StrOp::PipeTake => (126, "kova_pipe_take", 3),
        StrOp::PipeClose => (127, "kova_pipe_close", 1),
        StrOp::PipeSelect => (128, "kova_pipe_select", 4),
        StrOp::Spawn => (129, "kova_spawn", 3),
        StrOp::CharTest => (130, "kova_char_test", 2),
        StrOp::Cores => (131, "kova_cores", 0),
        StrOp::ThreadId => (140, "kova_thread_id", 0),
        StrOp::Unlisten => (141, "kova_unlisten", 1),
        StrOp::Pack => (132, "kova_pack", 2),
        StrOp::Net => (133, "kova_net", 4),
        StrOp::NetBytes => (134, "kova_net_bytes", 5),
        StrOp::UiDialog => (137, "kova_ui_dialog", 3),
        StrOp::Sound => (138, "kova_sound", 1),
        StrOp::Append => (139, "kova_str_append", 2),
        StrOp::PointerRead => (135, "kova_pointer_read", 2),
        StrOp::PointerWrite => (136, "kova_pointer_write", 2),
        StrOp::SecureRandom => (76, "kova_secure_random", 2),
        StrOp::SecureToken => (77, "kova_secure_token", 1),
        StrOp::Uuid => (78, "kova_uuid", 0),
        StrOp::Sha256 => (79, "kova_sha256", 1),
        StrOp::Hmac => (80, "kova_hmac_sha256", 2),
        StrOp::ToBase64 => (81, "kova_to_base64", 1),
        StrOp::ToBase64Url => (82, "kova_to_base64url", 1),
        StrOp::FromBase64 => (83, "kova_from_base64", 1),
        StrOp::FromBase64Url => (84, "kova_from_base64url", 1),
        StrOp::FileSha256 => (85, "kova_file_sha256", 1),
        StrOp::SecureKey => (86, "kova_secure_key", 0),
        StrOp::Encrypt => (87, "kova_encrypt", 2),
        StrOp::Decrypt => (88, "kova_decrypt", 2),
        StrOp::PasswordHash => (89, "kova_password_hash", 3),
        StrOp::PasswordMatches => (90, "kova_password_matches", 2),
        StrOp::Paint => (91, "kova_str_paint", 2),
        StrOp::Log => (92, "kova_log", 2),
        StrOp::LogLevel => (93, "kova_log_level", 1),
        StrOp::CText => (94, "kova_c_text", 2),
        StrOp::CFree => (95, "kova_c_free", 1),
        StrOp::FromCText => (96, "kova_from_c_text", 1),
        StrOp::ExternAddress => (97, "kova_extern", 5),
        StrOp::CWideText => (98, "kova_c_wide_text", 2),
        StrOp::CWideFree => (99, "kova_c_wide_free", 1),
        StrOp::FromCWideText => (100, "kova_from_c_wide_text", 1),
        StrOp::CRead => (101, "kova_c_read", 3),
        StrOp::UiShow => (102, "kova_ui_show", 4),
        StrOp::UiTyped => (103, "kova_ui_typed", 0),
    }
}

fn make_object(p: &Program, files: &[String], lang: Option<usize>, triple: target_lexicon::Triple, windows_arm: bool, system: &'static str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut flags = settings::builder();
    flags.set("opt_level", "speed")?;
    // Code that runs at any address, as macOS wants it; not for Windows on arm64, where Cranelift
    // writes addresses instead (Windows moves them with the program: `link::pe`'s `.reloc`), and
    // touches each page of a big stack frame, as Windows wants.
    flags.set("is_pic", if windows_arm { "false" } else { "true" })?;
    if windows_arm {
        flags.set("enable_probestack", "true")?;
        flags.set("probestack_strategy", "inline")?;
    }
    // A function returning many values (big tuple): Cranelift stores them in memory.
    flags.set("enable_multi_ret_implicit_sret", "true")?;
    // x86-64: SSE4.1 (every processor since 2008) makes `floor`/`ceil`/`trunc` one instruction
    // instead of a library call, which also kept values of a float loop on the stack.
    let mut isa = cranelift_codegen::isa::lookup(triple.clone())?;
    if triple.architecture == target_lexicon::Architecture::X86_64 {
        isa.enable("has_sse41")?;
    }
    let isa = isa.finish(settings::Flags::new(flags))?;
    // One section per function, so that the linker drops the unused ones (`--gc-sections`).
    let mut builder = ObjectBuilder::new(isa, "kova", default_libcall_names())?;
    builder.per_function_section(true);
    let mut module = ObjectModule::new(builder);

    let call_conv = module.isa().default_call_conv();
    let abi = match (module.isa().triple().architecture, module.isa().triple().operating_system) {
        (target_lexicon::Architecture::Aarch64(_), _) => Abi::Arm64,
        (_, target_lexicon::OperatingSystem::Windows) => Abi::Win64,
        _ => Abi::SysV,
    };
    let config = module.isa().frontend_config();
    let signature = |params: &[Scalar], returns: &[Scalar]| {
        let mut s = Signature::new(call_conv);
        s.params.extend(params.iter().map(|&t| AbiParam::new(machine_type(t))));
        s.returns.extend(returns.iter().map(|&t| AbiParam::new(machine_type(t))));
        s
    };
    let ints = [Scalar::Int; 7];
    let rt = Runtime {
        print: module.declare_function("kova_print", Linkage::Import, &signature(&ints[..3], &[]))?,
        fault: module.declare_function("kova_fault", Linkage::Import, &signature(&ints[..3], &[]))?,
        write_text: module.declare_function("kova_write_text", Linkage::Import, &signature(&ints[..2], &[]))?,
        write_label: module.declare_function("kova_write_label", Linkage::Import, &signature(&ints[..1], &[]))?,
        write_value: module.declare_function("kova_write_value", Linkage::Import, &signature(&ints[..2], &[]))?,
        fail: module.declare_function("kova_fail", Linkage::Import, &signature(&[], &[]))?,
        exit: module.declare_function("kova_exit", Linkage::Import, &signature(&ints[..1], &[]))?,
        math: module.declare_function("kova_math", Linkage::Import, &signature(&[Scalar::Int, Scalar::Float, Scalar::Float], &[Scalar::Float]))?,
        str_new: module.declare_function("kova_str_new", Linkage::Import, &signature(&ints[..2], &ints[..1]))?,
        str_free: module.declare_function("kova_str_free", Linkage::Import, &signature(&ints[..1], &[]))?,
        shows: {
            let mut ids = vec![];
            for name in ["int", "bool", "float", "char", "string", "site"] {
                ids.push(module.declare_function(&format!("kova_show_{name}"), Linkage::Import, &signature(&ints[..2], &[]))?);
            }
            ids.try_into().unwrap()
        },
        str_ops: {
            let mut ids = vec![];
            for op in [StrOp::Concat, StrOp::Eq, StrOp::Length, StrOp::Clone, StrOp::Format(Show::Int), StrOp::IsInt, StrOp::ToInt, StrOp::ReadFile, StrOp::ReadLine, StrOp::Less, StrOp::Trim, StrOp::Contains, StrOp::StartsWith, StrOp::EndsWith, StrOp::Replace, StrOp::Split, StrOp::Words, StrOp::Chars, StrOp::Args, StrOp::BigAdd, StrOp::BigSub, StrOp::BigMul, StrOp::BigDiv, StrOp::BigRem, StrOp::BigLess, StrOp::Hash, StrOp::WriteFile, StrOp::AppendFile, StrOp::MakeDir, StrOp::RemoveFile, StrOp::ListDir, StrOp::Exists, StrOp::ToUpper, StrOp::ToLower, StrOp::Find, StrOp::Slice, StrOp::Repeat, StrOp::Join, StrOp::IsFloat, StrOp::ToFloat, StrOp::Now, StrOp::Sleep, StrOp::Random, StrOp::LocalNow, StrOp::ToDate, StrOp::ToDateTime, StrOp::Web, StrOp::JsonParse, StrOp::JsonQuote, StrOp::Listen, StrOp::Accept, StrOp::Reply, StrOp::UrlPath, StrOp::UrlQuery, StrOp::StatusText, StrOp::FileToServe, StrOp::Workers, StrOp::Parallel, StrOp::Next, StrOp::CopyFile, StrOp::MoveFile, StrOp::FileSize, StrOp::Modified, StrOp::IsFolder, StrOp::Matching, StrOp::Env, StrOp::Run, StrOp::Wrap, StrOp::Matches, StrOp::AllMatches, StrOp::ReplaceMatches, StrOp::Groups, StrOp::CsvRead, StrOp::CsvWrite, StrOp::Mean, StrOp::Median, StrOp::SecureRandom, StrOp::SecureToken, StrOp::Uuid, StrOp::Sha256, StrOp::Hmac, StrOp::ToBase64, StrOp::ToBase64Url, StrOp::FromBase64, StrOp::FromBase64Url, StrOp::FileSha256, StrOp::SecureKey, StrOp::Encrypt, StrOp::Decrypt, StrOp::PasswordHash, StrOp::PasswordMatches, StrOp::Paint, StrOp::Log, StrOp::LogLevel, StrOp::CText, StrOp::CFree, StrOp::FromCText, StrOp::ExternAddress, StrOp::CWideText, StrOp::CWideFree, StrOp::FromCWideText, StrOp::CRead, StrOp::UiShow, StrOp::UiTyped, StrOp::Lines, StrOp::Fixed, StrOp::RoundTo, StrOp::UiDraw, StrOp::UiDrawn, StrOp::UiAct, StrOp::UiRoom, StrOp::UiPlace, StrOp::Reversed, StrOp::ToBool, StrOp::ToBigInt, StrOp::Padded, StrOp::PaddedLeft, StrOp::ReadBytes, StrOp::WriteBytes, StrOp::NotBytes, StrOp::BytesText, StrOp::TextBytes, StrOp::PipeNew, StrOp::PipeRetain, StrOp::PipeRelease, StrOp::PipePut, StrOp::PipeTake, StrOp::PipeClose, StrOp::PipeSelect, StrOp::Spawn, StrOp::CharTest, StrOp::Cores, StrOp::Pack, StrOp::Net, StrOp::NetBytes, StrOp::PointerRead, StrOp::PointerWrite, StrOp::UiDialog, StrOp::Sound, StrOp::Append, StrOp::ThreadId, StrOp::Unlisten] {
                let (_, name, n) = str_op(op);
                ids.push(module.declare_function(name, Linkage::Import, &signature(&ints[..n], &ints[..1]))?);
            }
            ids.try_into().unwrap()
        },
        lists: {
            let mut ids = vec![];
            for (name, n, r) in LIST_FUNCTIONS {
                ids.push(module.declare_function(name, Linkage::Import, &signature(&ints[..n], &ints[..r]))?);
            }
            ids.try_into().unwrap()
        },
    };
    // The texts of contract messages and String literals, a single copy of each in the executable.
    let mut data: HashMap<String, DataId> = HashMap::new();
    let mut ids = vec![];
    for (i, f) in p.functions.iter().enumerate() {
        let sig = signature(&f.locals[..f.nb_params], &f.returns);
        let id = if Some(i) == p.main {
            module.declare_function("kova_main", Linkage::Export, &sig)?
        } else {
            module.declare_function(&format!("kova_f{i}"), Linkage::Local, &sig)?
        };
        ids.push(id);
    }

    // The trampolines C calls back (`Inst::Callback`, PLAN Part 4 "`extern`, step 2"): one per
    // function given to C, with the C types: an `int` widened on the way in, narrowed on the way out.
    let narrow = |c: &crate::types::CType| matches!(c, crate::types::CType::Int32 | crate::types::CType::Bool);
    let c_type = |c: &crate::types::CType| if narrow(c) { I32 } else if *c == crate::types::CType::Float { F64 } else { I64 };
    let mut trampolines = HashMap::new();
    for inst in p.functions.iter().flat_map(|f| &f.blocks).flat_map(|b| &b.insts) {
        if let Inst::Callback(_, g, params, result) = inst
            && !trampolines.contains_key(g)
        {
            let mut sig = Signature::new(call_conv);
            sig.params.extend(params.iter().map(|c| AbiParam::new(c_type(c))));
            sig.returns.extend((*result != crate::types::CType::Nothing).then(|| AbiParam::new(c_type(result))));
            let id = module.declare_function(&format!("kova_c{g}"), Linkage::Local, &sig)?;
            trampolines.insert(*g, (id, sig, params.clone(), *result));
        }
    }

    let mut ctx = module.make_context();
    let mut fbc = FunctionBuilderContext::new();
    for (&g, (id, sig, params, result)) in &trampolines {
        ctx.func.signature = sig.clone();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
        let target = module.declare_func_in_func(ids[g], b.func);
        let start = b.create_block();
        b.append_block_params_for_function_params(start);
        b.switch_to_block(start);
        b.seal_block(start);
        let mut args = vec![];
        for (v, c) in b.block_params(start).to_vec().into_iter().zip(params) {
            args.push(if narrow(c) { b.ins().sextend(I64, v) } else { v });
        }
        let call = b.ins().call(target, &args);
        let mut rets = b.inst_results(call).to_vec();
        if narrow(result) {
            rets = vec![b.ins().ireduce(I32, rets[0])];
        }
        b.ins().return_(&rets);
        b.finalize(config);
        module.define_function(*id, &mut ctx)?;
        module.clear_context(&mut ctx);
    }
    for (i, f) in p.functions.iter().enumerate() {
        ctx.func.signature = signature(&f.locals[..f.nb_params], &f.returns);
        let b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
        let refs: Vec<FuncRef> = ids.iter().map(|&id| module.declare_func_in_func(id, b.func)).collect();
        let rt_print = module.declare_func_in_func(rt.print, b.func);
        let rt_fault = module.declare_func_in_func(rt.fault, b.func);
        let mut texts = HashMap::new();
        let used = f.blocks.iter().flat_map(|b| &b.insts).flat_map(|i| match i {
            Inst::Fail(m) => m
                .iter()
                .filter_map(|m| match m {
                    Piece::Text(t) => Some(t.as_str()),
                    Piece::File(i) => Some(files[*i].as_str()),
                    Piece::Value(..) | Piece::Label(_) => None,
                })
                .collect(),
            Inst::Text(_, t) => vec![t.as_str()],
            Inst::Extern(_, k, _, _) => <[&str; 2]>::from(p.externs[*k].names(system)).to_vec(),
            _ => vec![],
        });
        for t in used {
            if !data.contains_key(t) {
                let id = module.declare_data(&format!("kova_text{}", data.len()), Linkage::Local, false, false)?;
                let mut d = DataDescription::new();
                // A final 0 byte: an empty text still gets an address.
                d.define([t.as_bytes(), &[0]].concat().into());
                module.define_data(id, &d)?;
                data.insert(t.to_string(), id);
            }
            texts.entry(t.to_string()).or_insert_with(|| module.declare_data_in_func(data[t], b.func));
        }
        let strings = Strings {
            new: module.declare_func_in_func(rt.str_new, b.func),
            free: module.declare_func_in_func(rt.str_free, b.func),
            ops: rt.str_ops.map(|id| module.declare_func_in_func(id, b.func)),
            shows: rt.shows.map(|id| module.declare_func_in_func(id, b.func)),
        };
        let fail = Fail {
            write_text: module.declare_func_in_func(rt.write_text, b.func),
            write_label: module.declare_func_in_func(rt.write_label, b.func),
            write_value: module.declare_func_in_func(rt.write_value, b.func),
            stop: module.declare_func_in_func(rt.fail, b.func),
            exit: module.declare_func_in_func(rt.exit, b.func),
            texts,
            files: files.to_vec(),
        };
        let lists = rt.lists.map(|id| module.declare_func_in_func(id, b.func));
        let math = module.declare_func_in_func(rt.math, b.func);
        let callbacks = trampolines.iter().map(|(&g, (id, ..))| (g, module.declare_func_in_func(*id, b.func))).collect();
        Generator { b, vars: vec![], types: f.locals.clone(), call_conv, rt_fault, fail, strings, lists, math, externs: &p.externs, system, abi, c_structs: &p.c_structs, callbacks, deferred: None, unread: vec![] }.function(f, &refs, rt_print, config);
        module.define_function(ids[i], &mut ctx)?;
        module.clear_context(&mut ctx);
    }
    // The runtime's icon: a Mac takes its own .icns as it is (all its sizes), else the PNG.
    let icon = match &p.icon {
        None => &[][..],
        // Android's launcher reads the app's own resource (src/android.rs).
        Some(_) if system == "android" => &[][..],
        Some(i) if system == "mac" && i.original.starts_with(b"icns") => &i.original,
        Some(i) => &i.png,
    };
    runtime_texts(&mut module, lang, files, icon)?;
    Ok(module.finish().emit()?)
}

/// What the runtime reads to write its messages (runtime/kova.rs: `kova_texts`, `kova_langs`…):
/// `kova_nb_texts` texts per language, in the order of `locale::RUNTIME`; the languages' codes;
/// the source files' paths; the `header`'s language (`kova_forced_lang`), or -1. Each text ends
/// with a 0 byte, as C wants it.
fn runtime_texts(module: &mut ObjectModule, forced: Option<usize>, files: &[String], icon: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut made = 0;
    let mut table = |module: &mut ObjectModule, name: &str, items: Vec<String>| -> Result<(), Box<dyn std::error::Error>> {
        let mut d = DataDescription::new();
        // Not `define_zeroinit`: that would be a zeroed section, which keeps no addresses.
        d.define(vec![0; items.len().max(1) * 8].into());
        d.set_align(8);
        for (i, item) in items.iter().enumerate() {
            let id = module.declare_data(&format!("kova_runtime_text{made}"), Linkage::Local, false, false)?;
            made += 1;
            let mut text = DataDescription::new();
            text.define([item.as_bytes(), &[0]].concat().into());
            module.define_data(id, &text)?;
            let address = module.declare_data_in_data(id, &mut d);
            d.write_data_addr(i as u32 * 8, address, 0);
        }
        let id = module.declare_data(name, Linkage::Export, false, false)?;
        Ok(module.define_data(id, &d)?)
    };
    let langs = locale::LANGUAGES.len();
    // The holes the runtime fills stay written `{name}`.
    let kept = |k: &str| locale::RUNTIME_HOLES.iter().find(|(key, _)| *key == k).map_or(vec![], |(_, h)| h.iter().map(|h| (*h, format!("{{{h}}}"))).collect());
    let texts = (0..langs)
        .flat_map(|l| {
            locale::RUNTIME.iter().map(move |k| {
                let holes = kept(k);
                let args: Vec<(&str, &dyn std::fmt::Display)> = holes.iter().map(|(h, v)| (*h, v as &dyn std::fmt::Display)).collect();
                locale::text_in(l, k, &args)
            })
        })
        .collect();
    table(module, "kova_texts", texts)?;
    table(module, "kova_langs", locale::LANGUAGES.iter().map(|(code, _)| code.to_string()).collect())?;
    table(module, "kova_files", files.to_vec())?;
    for (name, value) in [("kova_nb_langs", langs as i32), ("kova_nb_texts", locale::RUNTIME.len() as i32), ("kova_forced_lang", forced.map_or(-1, |l| l as i32))] {
        let mut d = DataDescription::new();
        d.define(value.to_le_bytes().into());
        d.set_align(4); // arm64 reads it with an instruction that needs it
        let id = module.declare_data(name, Linkage::Export, false, false)?;
        module.define_data(id, &d)?;
    }
    // The `header`'s icon (a PNG), for the windows of `import ui`; its size first.
    let mut d = DataDescription::new();
    d.define([&(icon.len() as u64).to_le_bytes()[..], icon].concat().into());
    d.set_align(8);
    let id = module.declare_data("kova_icon", Linkage::Export, false, false)?;
    module.define_data(id, &d)?;
    Ok(())
}

/// The number of a text of the runtime (`kova_texts` in the generated C).
pub fn runtime_text(key: &str) -> i64 {
    locale::RUNTIME.iter().position(|k| *k == key).expect("key of locale::RUNTIME") as i64
}

fn machine_type(t: Scalar) -> cranelift_codegen::ir::Type {
    match t {
        Scalar::Int => I64,
        Scalar::Float => F64,
    }
}

struct Generator<'a> {
    b: FunctionBuilder<'a>,
    vars: Vec<Variable>,
    types: Vec<Scalar>,
    /// For the signature of a block called through its address (`CallIndirect`).
    call_conv: CallConv,
    rt_fault: FuncRef,
    fail: Fail,
    strings: Strings,
    /// See `LIST_FUNCTIONS`.
    lists: [FuncRef; 10],
    /// `kova_math(op, x, y)`: `sin`, `pow`… (`shared::math`).
    math: FuncRef,
    externs: &'a [crate::types::ExternFn],
    /// The system it is made for: an extern's names on it (`ExternFn::names`).
    system: &'static str,
    abi: Abi,
    c_structs: &'a [Vec<crate::types::CType>],
    /// The trampolines C calls back, by the number of the function each one calls.
    callbacks: HashMap<usize, FuncRef>,
    /// While the two sides of an `if` are both computed (`converted`): the errors they would stop
    /// the program with, kept to be raised only if their side is the one taken.
    deferred: Option<Vec<(Value, Fault, Loc)>>,
    /// Locals that appear once in the function: the one instruction writing them (a List read nobody
    /// uses, as `flags[j] := false` makes) is not generated.
    unread: Vec<bool>,
}

/// The local an instruction writes, if it is one of those an `if` may have computed
/// ahead (`if_conversion`).
fn assigned(inst: &Inst) -> Option<Local> {
    match inst {
        Inst::Const(d, _) | Inst::Copy(d, _) | Inst::Not(d, _) | Inst::Neg(d, ..) | Inst::Binary(d, ..) | Inst::FBinary(d, ..) | Inst::FNeg(d, _) => Some(*d),
        _ => None,
    }
}

/// Can block `k`, ending on a branch to `yes` or `no`, have its `if` computed without jumping?
/// The join block it gives: each side is a few harmless instructions reached only from `k` and
/// ending on a jump there (a side may be the join itself: an `if` with no `else`).
fn if_conversion(f: &Function, preds: &[usize], k: usize, yes: usize, no: usize) -> Option<usize> {
    let side = |s: usize| -> Option<usize> {
        let b = &f.blocks[s];
        let End::Jump(join) = b.end else { return None };
        let mut constants: HashMap<Local, i64> = HashMap::new();
        let harmless = b.insts.len() <= 8
            && preds[s] == 1
            && s > k
            && b.insts.iter().all(|i| match i {
                Inst::Const(d, v) => {
                    constants.insert(*d, *v);
                    true
                }
                // A division by a number known to be neither 0 nor -1 cannot stop the program.
                Inst::Binary(_, Op::Div | Op::Rem, _, divisor, _) => matches!(constants.get(divisor), Some(v) if *v != 0 && *v != -1),
                Inst::Binary(..) | Inst::Copy(..) | Inst::Not(..) | Inst::Neg(..) | Inst::FNeg(..) => true,
                Inst::FBinary(_, op, ..) => *op != Op::Div,
                _ => false,
            });
        harmless.then_some(join)
    };
    if yes == no {
        return None;
    }
    match (side(yes), side(no)) {
        (Some(a), Some(b)) if a == b && a != k && a != yes && a != no => Some(a),
        (Some(a), _) if a == no => Some(no),
        (_, Some(b)) if b == yes => Some(yes),
        _ => None,
    }
}

/// How the processor's C passes a struct by value.
#[derive(Clone, Copy)]
enum Abi {
    /// x86-64 Linux and Mac.
    SysV,
    /// x86-64 Windows.
    Win64,
    /// arm64, every system.
    Arm64,
}

/// How a struct given by value (`copy Rect`) crosses, from its copy in a stack slot (PLAN Part 4
/// "`extern`, structs by value"): in registers, each one loaded from (type, offset); or the copy's
/// address, given as a pointer (`Address`) or for Cranelift to copy onto the stack (`Stack`). A
/// result that is not in registers is written by C where a hidden pointer says.
#[derive(Debug, PartialEq)]
enum ByValue {
    Registers(Vec<(cranelift_codegen::ir::Type, i32)>),
    Address,
    Stack,
}

fn by_value(abi: Abi, leaves: &[(usize, crate::types::CType)], size: usize) -> ByValue {
    use crate::types::CType::Float;
    let eights = |of: &dyn Fn(usize) -> cranelift_codegen::ir::Type| (0..size.div_ceil(8)).map(|i| (of(i), 8 * i as i32)).collect();
    match abi {
        // 1, 2, 4 or 8 bytes in one integer register, even Floats; anything else by its address.
        Abi::Win64 if size.is_power_of_two() && size <= 8 => ByValue::Registers(vec![(I64, 0)]),
        Abi::Win64 => ByValue::Address,
        // Up to 4 Floats, each in its own register; else up to 16 bytes in one or two.
        Abi::Arm64 if leaves.len() <= 4 && leaves.iter().all(|&(_, c)| c == Float) => ByValue::Registers(leaves.iter().map(|&(o, _)| (F64, o as i32)).collect()),
        Abi::Arm64 if size <= 16 => ByValue::Registers(eights(&|_| I64)),
        Abi::Arm64 => ByValue::Address,
        // Each 8 bytes in a Float register if only Floats lie there, else in an integer one.
        // ponytail: when the registers run out, C wants the whole struct on the stack, Cranelift
        // may split it; reached only past 6 integer or 8 Float arguments.
        Abi::SysV if size <= 16 => ByValue::Registers(eights(&|i| if leaves.iter().filter(|(o, _)| o / 8 == i).all(|&(_, c)| c == Float) { F64 } else { I64 })),
        Abi::SysV => ByValue::Stack,
    }
}

/// The runtime functions for Strings (`kova_str_*` in `runtime/kova.rs`).
struct Strings {
    new: FuncRef,
    free: FuncRef,
    ops: [FuncRef; STR_OPS],
    shows: [FuncRef; 6],
}

/// What is needed to write the message of a broken contract.
struct Fail {
    write_text: FuncRef,
    write_label: FuncRef,
    write_value: FuncRef,
    stop: FuncRef,
    /// `kova_exit`, for `exit(code)`.
    exit: FuncRef,
    texts: HashMap<String, GlobalValue>,
    files: Vec<String>,
}

impl Generator<'_> {
    fn function(mut self, f: &Function, refs: &[FuncRef], rt_print: FuncRef, config: TargetFrontendConfig) {
        let b = &mut self.b;
        self.vars = f.locals.iter().map(|&t| b.declare_var(machine_type(t))).collect();
        let blocks: Vec<Block> = f.blocks.iter().map(|_| b.create_block()).collect();

        // Entry block: stores the parameters in their variables, then jumps to block 0.
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let params = b.block_params(entry).to_vec();
        for (i, v) in params.into_iter().enumerate() {
            b.def_var(self.vars[i], v);
        }
        for (i, &t) in f.locals.iter().enumerate().skip(f.nb_params) {
            let zero = match t {
                Scalar::Int => b.ins().iconst(I64, 0),
                Scalar::Float => b.ins().f64const(0.0),
            };
            b.def_var(self.vars[i], zero);
        }
        b.ins().jump(blocks[0], &[]);

        let mut seen = vec![0usize; f.locals.len()];
        for block in &f.blocks {
            for inst in &block.insts {
                crate::inline::locals(&mut inst.clone(), &mut |l| seen[*l] += 1);
            }
            match &block.end {
                End::Branch(c, ..) => seen[*c] += 1,
                End::Return(values) => values.iter().for_each(|&v| seen[v] += 1),
                _ => {}
            }
        }
        self.unread = seen.iter().enumerate().map(|(l, &n)| n == 1 && l >= f.nb_params).collect();

        let mut preds = vec![0usize; f.blocks.len()];
        for block in &f.blocks {
            match block.end {
                End::Jump(a) => preds[a] += 1,
                End::Branch(_, a, b) => {
                    preds[a] += 1;
                    preds[b] += 1;
                }
                _ => {}
            }
        }
        // How often each local is named: a local named only inside the two sides of an `if` is
        // theirs alone, and needs no value afterwards (`converted`).
        let mut mentions = vec![0usize; f.locals.len()];
        for block in &f.blocks {
            for inst in &block.insts {
                crate::inline::locals(&mut inst.clone(), &mut |l| mentions[*l] += 1);
            }
            match &block.end {
                End::Branch(c, ..) => mentions[*c] += 1,
                End::Return(v) => v.iter().for_each(|&l| mentions[l] += 1),
                _ => {}
            }
        }
        let mut gone = vec![false; f.blocks.len()];
        for (k, block) in f.blocks.iter().enumerate() {
            if gone[k] {
                continue;
            }
            self.b.switch_to_block(blocks[k]);
            for inst in &block.insts {
                self.inst(inst, refs, rt_print);
            }
            // `if c { a := x } else { a := y }` on small, harmless blocks: both are computed and
            // `select` chooses, which the processor does without a jump to guess.
            if let End::Branch(c, yes, no) = block.end {
                if let Some(join) = if_conversion(f, &preds, k, yes, no) {
                    let side = |s: usize| (s != join).then(|| &f.blocks[s]);
                    self.converted(c, side(yes), side(no), &mentions, refs, rt_print);
                    gone[yes] |= yes != join;
                    gone[no] |= no != join;
                    self.b.ins().jump(blocks[join], &[]);
                    continue;
                }
            }
            let b = &mut self.b;
            match &block.end {
                End::Jump(s) => {
                    b.ins().jump(blocks[*s], &[]);
                }
                End::Branch(c, yes, no) => {
                    let c = b.use_var(self.vars[*c]);
                    b.ins().brif(c, blocks[*yes], &[], blocks[*no], &[]);
                }
                End::Return(v) => {
                    let vals: Vec<Value> = v.iter().map(|&l| b.use_var(self.vars[l])).collect();
                    b.ins().return_(&vals);
                }
                End::Unreachable => {
                    b.ins().trap(TrapCode::unwrap_user(1));
                }
            }
        }
        self.b.seal_all_blocks();
        self.b.finalize(config);
    }

    /// The two sides of an `if` (one may be missing), both computed here, then each local either
    /// of them changes takes the value of the side taken. A side's error is kept for `fault_if`
    /// to raise only when that side is the one taken.
    fn converted(&mut self, c: Local, yes: Option<&KBlock>, no: Option<&KBlock>, mentions: &[usize], refs: &[FuncRef], rt_print: FuncRef) {
        let cond = self.read(c);
        let cond = self.b.ins().icmp_imm_s(IntCC::NotEqual, cond, 0);
        let not_cond = self.b.ins().bxor_imm_s(cond, 1);
        let mut changed: Vec<Local> = vec![];
        let mut inside = vec![0usize; mentions.len()];
        for block in [yes, no].into_iter().flatten() {
            for inst in &block.insts {
                crate::inline::locals(&mut inst.clone(), &mut |l| inside[*l] += 1);
            }
        }
        for block in [yes, no].into_iter().flatten() {
            for inst in &block.insts {
                if let Some(d) = assigned(inst) {
                    // Named nowhere else: nobody reads it after the `if`.
                    if !changed.contains(&d) && inside[d] < mentions[d] {
                        changed.push(d);
                    }
                }
            }
        }
        let before: Vec<Value> = changed.iter().map(|&l| self.read(l)).collect();
        let mut sides: Vec<Vec<Value>> = vec![];
        let mut errors = vec![];
        for (block, taken) in [(yes, cond), (no, not_cond)] {
            self.deferred = Some(vec![]);
            for inst in block.into_iter().flat_map(|b| &b.insts) {
                self.inst(inst, refs, rt_print);
            }
            errors.push((taken, self.deferred.take().unwrap()));
            sides.push(changed.iter().map(|&l| self.read(l)).collect());
            for (&l, &v) in changed.iter().zip(&before) {
                self.b.def_var(self.vars[l], v);
            }
        }
        // One test for all the errors of the sides; which one it was is found only if there is one.
        let mut raised: Vec<(Value, Fault, Loc)> = vec![];
        for (taken, later) in errors {
            for (flag, fault, loc) in later {
                raised.push((self.b.ins().band(flag, taken), fault, loc));
            }
        }
        if let Some((first, _, _)) = raised.first().copied() {
            let any = raised[1..].iter().fold(first, |any, (flag, ..)| self.b.ins().bor(any, *flag));
            let (slow, next) = (self.b.create_block(), self.b.create_block());
            self.b.set_cold_block(slow);
            self.b.ins().brif(any, slow, &[], next, &[]);
            self.b.switch_to_block(slow);
            for (flag, fault, loc) in raised {
                self.fault_if(flag, fault, loc);
            }
            self.b.ins().trap(TrapCode::unwrap_user(1));
            self.b.switch_to_block(next);
        }
        for (k, &l) in changed.iter().enumerate() {
            let v = self.b.ins().select(cond, sides[0][k], sides[1][k]);
            self.b.def_var(self.vars[l], v);
        }
    }

    fn read(&mut self, l: Local) -> Value {
        self.b.use_var(self.vars[l])
    }

    /// If `cond` is true: calls `kova_fault` (which stops the program).
    /// The address of slot `k` of element `i` of a List whose slots start at `data`.
    /// The address of slot `k` of element `i`; `known` is the element's width when the KIR knows it
    /// (then no load, and a multiplication by a constant).
    fn list_slot(&mut self, l: Value, data: Value, i: Value, k: usize, known: usize) -> Value {
        let first = if known > 0 {
            self.b.ins().imul_imm_s(i, known as i64)
        } else {
            let width = self.b.ins().load(I64, MemFlagsData::trusted(), l, 16);
            self.b.ins().imul(i, width)
        };
        let slot = self.b.ins().iadd_imm_s(first, k as i64);
        let bytes = self.b.ins().ishl_imm_u(slot, 3);
        self.b.ins().iadd(data, bytes)
    }

    fn fault_if(&mut self, cond: Value, fault: Fault, loc: Loc) {
        if let Some(later) = &mut self.deferred {
            later.push((cond, fault, loc));
            return;
        }
        let b = &mut self.b;
        let (fault_block, next) = (b.create_block(), b.create_block());
        b.set_cold_block(fault_block);
        b.ins().brif(cond, fault_block, &[], next, &[]);
        b.switch_to_block(fault_block);
        let args = [runtime_text(fault.key()), loc.packed(), loc.col as i64].map(|v| b.ins().iconst(I64, v));
        b.ins().call(self.rt_fault, &args);
        b.ins().trap(TrapCode::unwrap_user(1));
        b.switch_to_block(next);
    }

    /// A C function (PLAN Part 4 "`extern`, step 1"): its address from the runtime (found at the
    /// first call), then a call with its own signature. A `var` parameter is the address of a
    /// stack slot holding the value, read back after.
    fn extern_call(&mut self, d: &[Local], k: usize, args: &[Local], loc: Loc) {
        use crate::types::CType;
        let f = &self.externs[k];
        let (library, symbol) = f.names(self.system);
        let (library, symbol) = (self.fail.texts[library], self.fail.texts[symbol]);
        let b = &mut self.b;
        let (library, symbol) = (b.ins().symbol_value(I64, library), b.ins().symbol_value(I64, symbol));
        let [number, line, col] = [k as i64, loc.packed(), loc.col as i64].map(|v| b.ins().iconst(I64, v));
        let call = b.ins().call(self.strings.ops[str_op(StrOp::ExternAddress).0], &[number, library, symbol, line, col]);
        let address = b.inst_results(call)[0];
        let narrow = |c: CType| matches!(c, CType::Int32 | CType::Bool);
        let mut sig = Signature::new(self.call_conv);
        let (mut vals, mut slots) = (vec![], vec![]);
        let mut args = args.iter();
        for (i, &(c, var)) in f.params.iter().enumerate() {
            // A struct: its leaves stored where C reads them, its address given (PLAN Part 4
            // "`extern`, step 3"); after a `var` one, read back. By value, maybe loaded into
            // registers from there.
            if let CType::Struct(s) = c {
                let (leaves, size, align) = crate::types::c_layout(s, self.c_structs);
                let b = &mut self.b;
                // Rounded up to 8 bytes: registers are loaded 8 bytes at a time.
                let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, size.next_multiple_of(8) as u32, align.max(8).trailing_zeros() as u8));
                for &(offset, c) in &leaves {
                    let v = b.use_var(self.vars[*args.next().expect("a slot per leaf")]);
                    let v = if narrow(c) { b.ins().ireduce(I32, v) } else { v };
                    b.ins().stack_store(I64, v, slot, offset as i32);
                }
                match f.by_value.contains(&i).then(|| by_value(self.abi, &leaves, size)) {
                    Some(ByValue::Registers(parts)) => {
                        for (t, offset) in parts {
                            vals.push(b.ins().stack_load(I64, t, slot, offset));
                            sig.params.push(AbiParam::new(t));
                        }
                    }
                    Some(ByValue::Stack) => {
                        vals.push(b.ins().stack_addr(I64, slot, 0));
                        sig.params.push(AbiParam::special(I64, ArgumentPurpose::StructArgument(size.next_multiple_of(8) as u32)));
                    }
                    _ => {
                        vals.push(b.ins().stack_addr(I64, slot, 0));
                        sig.params.push(AbiParam::new(I64));
                    }
                }
                if var {
                    slots.push((slot, leaves));
                }
                continue;
            }
            let l = *args.next().expect("a slot per parameter");
            let v = self.b.use_var(self.vars[l]);
            let b = &mut self.b;
            if var {
                let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
                let v = if narrow(c) { b.ins().ireduce(I32, v) } else { v };
                b.ins().stack_store(I64, v, slot, 0);
                vals.push(b.ins().stack_addr(I64, slot, 0));
                sig.params.push(AbiParam::new(I64));
                slots.push((slot, vec![(0, c)]));
            } else if narrow(c) {
                vals.push(b.ins().ireduce(I32, v));
                sig.params.push(AbiParam::new(I32));
            } else {
                vals.push(v);
                sig.params.push(AbiParam::new(if c == CType::Float { F64 } else { I64 }));
            }
        }
        // A struct given back by value: put in a stack slot, whose address the program reads as if
        // C had given it (`-> Time`).
        let copy_back = match f.result {
            CType::Struct(s) if f.by_value.contains(&f.params.len()) => {
                let (leaves, size, align) = crate::types::c_layout(s, self.c_structs);
                let data = StackSlotData::new(StackSlotKind::ExplicitSlot, size.next_multiple_of(8) as u32, align.max(8).trailing_zeros() as u8);
                Some((self.b.create_sized_stack_slot(data), by_value(self.abi, &leaves, size)))
            }
            _ => None,
        };
        let result = match f.result {
            _ if copy_back.is_some() => None,
            CType::Nothing => None,
            CType::Float => Some(F64),
            c if narrow(c) => Some(I32),
            _ => Some(I64),
        };
        sig.returns.extend(result.map(AbiParam::new));
        let b = &mut self.b;
        match &copy_back {
            Some((_, ByValue::Registers(parts))) => sig.returns.extend(parts.iter().map(|&(t, _)| AbiParam::new(t))),
            Some((slot, _)) => {
                vals.insert(0, b.ins().stack_addr(I64, *slot, 0));
                sig.params.insert(0, AbiParam::special(I64, ArgumentPurpose::StructReturn));
            }
            None => {}
        }
        let sig = b.import_signature(sig);
        let call = b.ins().call_indirect(sig, address, &vals);
        let mut outs = d.iter();
        if let Some((slot, passed)) = copy_back {
            if let ByValue::Registers(parts) = passed {
                for (&r, (_, offset)) in b.inst_results(call).to_vec().iter().zip(parts) {
                    b.ins().stack_store(I64, r, slot, offset);
                }
            }
            let at = b.ins().stack_addr(I64, slot, 0);
            b.def_var(self.vars[*outs.next().expect("a result slot")], at);
        }
        if let Some(t) = result {
            let r = b.inst_results(call)[0];
            let r = if t == I32 { b.ins().sextend(I64, r) } else { r };
            b.def_var(self.vars[*outs.next().expect("a result slot")], r);
        }
        for (slot, leaves) in slots {
            for (offset, c) in leaves {
                let offset = offset as i32;
                let v = match c {
                    CType::Float => b.ins().stack_load(I64, F64, slot, offset),
                    CType::Int32 => {
                        let v = b.ins().stack_load(I64, I32, slot, offset);
                        b.ins().sextend(I64, v)
                    }
                    // C wrote any `int`: Kova's Bool is 0 or 1.
                    CType::Bool => {
                        let v = b.ins().stack_load(I64, I32, slot, offset);
                        let v = b.ins().icmp_imm_s(IntCC::NotEqual, v, 0);
                        b.ins().uextend(I64, v)
                    }
                    _ => b.ins().stack_load(I64, I64, slot, offset),
                };
                b.def_var(self.vars[*outs.next().expect("a slot per var parameter")], v);
            }
        }
    }

    fn inst(&mut self, inst: &Inst, refs: &[FuncRef], rt_print: FuncRef) {
        match inst {
            Inst::Const(d, v) => {
                let v = match self.types[*d] {
                    Scalar::Int => self.b.ins().iconst(I64, *v),
                    Scalar::Float => self.b.ins().f64const(f64::from_bits(*v as u64)),
                };
                self.b.def_var(self.vars[*d], v);
            }
            Inst::FBinary(d, op, a, b, loc) => {
                let (a, b) = (self.read(*a), self.read(*b));
                let v = self.float_op(*op, a, b, *loc);
                self.b.def_var(self.vars[*d], v);
            }
            Inst::FNeg(d, a) => {
                let a = self.read(*a);
                let v = self.b.ins().fneg(a);
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Math(d, m, x, y) => {
                let op = self.b.ins().iconst(I64, *m as i64);
                let (x, y) = (self.read(*x), self.read(*y));
                let call = self.b.ins().call(self.math, &[op, x, y]);
                let v = self.b.inst_results(call)[0];
                self.b.def_var(self.vars[*d], v);
            }
            Inst::FUnary(d, op, a) => {
                let a = self.read(*a);
                let ins = self.b.ins();
                let v = match op {
                    FloatOp::Abs => ins.fabs(a),
                    FloatOp::Sqrt => ins.sqrt(a),
                    FloatOp::Floor => ins.floor(a),
                    FloatOp::Ceil => ins.ceil(a),
                    // Like Rust's `round` (interp.rs): the whole part, one further when the rest
                    // is at least a half (`x - trunc(x)` is exact).
                    FloatOp::Round => {
                        let t = ins.trunc(a);
                        let rest = self.b.ins().fsub(a, t);
                        let rest = self.b.ins().fabs(rest);
                        let half = self.b.ins().f64const(0.5);
                        let up = self.b.ins().fcmp(FloatCC::GreaterThanOrEqual, rest, half);
                        let one = self.b.ins().f64const(1.0);
                        let step = self.b.ins().fcopysign(one, a);
                        let further = self.b.ins().fadd(t, step);
                        self.b.ins().select(up, further, t)
                    }
                };
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Convert(d, c, a, loc) => {
                let a = self.read(*a);
                let v = match c {
                    Conversion::IntToFloat => self.b.ins().fcvt_from_sint(F64, a),
                    Conversion::FromBits => self.b.ins().bitcast(F64, MemFlagsData::new(), a),
                    Conversion::ToBits => self.b.ins().bitcast(I64, MemFlagsData::new(), a),
                    Conversion::FloatToInt => {
                        // "Ordered" comparisons: false for NaN, so NaN is refused.
                        let min = self.b.ins().f64const(-9223372036854775808.0);
                        let max = self.b.ins().f64const(9223372036854775808.0);
                        let big_enough = self.b.ins().fcmp(FloatCC::GreaterThanOrEqual, a, min);
                        let small_enough = self.b.ins().fcmp(FloatCC::LessThan, a, max);
                        let ok = self.b.ins().band(big_enough, small_enough);
                        let ko = self.b.ins().bxor_imm_s(ok, 1);
                        self.fault_if(ko, Fault::BadConversion, *loc);
                        self.b.ins().fcvt_to_sint(I64, a)
                    }
                };
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Copy(d, s) => {
                let v = self.read(*s);
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Not(d, a) => {
                let a = self.read(*a);
                let v = self.b.ins().bxor_imm_s(a, 1);
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Neg(d, a, loc) => {
                let a = self.read(*a);
                let zero = self.b.ins().iconst(I64, 0);
                let (v, overflow) = self.b.ins().ssub_overflow(zero, a);
                self.fault_if(overflow, Fault::Overflow, *loc);
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Binary(d, op, a, b, loc) => {
                let (a, b) = (self.read(*a), self.read(*b));
                let v = self.int_op(*op, a, b, *loc);
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Call(d, f, args) => {
                let vals: Vec<Value> = args.iter().map(|&l| self.read(l)).collect();
                let call = self.b.ins().call(refs[*f], &vals);
                let results = self.b.inst_results(call).to_vec();
                for (&d, r) in d.iter().zip(results) {
                    self.b.def_var(self.vars[d], r);
                }
            }
            Inst::Extern(d, k, args, loc) => self.extern_call(d, *k, args, *loc),
            Inst::Callback(d, f, ..) => {
                let address = self.b.ins().func_addr(I64, self.callbacks[f]);
                self.b.def_var(self.vars[*d], address);
            }
            Inst::FuncRef(d, f) => {
                let address = self.b.ins().func_addr(I64, refs[*f]);
                self.b.def_var(self.vars[*d], address);
            }
            // The signature comes from the slots given and received.
            Inst::CallIndirect(d, f, args) => {
                let mut sig = Signature::new(self.call_conv);
                sig.params.extend(args.iter().map(|&l| AbiParam::new(machine_type(self.types[l]))));
                sig.returns.extend(d.iter().map(|&l| AbiParam::new(machine_type(self.types[l]))));
                let sig = self.b.import_signature(sig);
                let callee = self.read(*f);
                let vals: Vec<Value> = args.iter().map(|&l| self.read(l)).collect();
                let call = self.b.ins().call_indirect(sig, callee, &vals);
                let results = self.b.inst_results(call).to_vec();
                for (&d, r) in d.iter().zip(results) {
                    self.b.def_var(self.vars[d], r);
                }
            }
            Inst::Text(d, t) => {
                let address = self.b.ins().symbol_value(I64, self.fail.texts[t]);
                let n = self.b.ins().iconst(I64, t.len() as i64);
                let call = self.b.ins().call(self.strings.new, &[address, n]);
                let v = self.b.inst_results(call)[0];
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Str(d, op, args) => {
                let vals: Vec<Value> = match op {
                    StrOp::Format(show) => {
                        let (v, show) = self.value_and_show(args[0], *show);
                        vec![v, show]
                    }
                    _ => args.iter().map(|&l| self.read(l)).collect(),
                };
                let call = self.b.ins().call(self.strings.ops[str_op(*op).0], &vals);
                let v = self.b.inst_results(call)[0];
                self.b.def_var(self.vars[*d], v);
            }
            Inst::Free(l) => {
                let v = self.read(*l);
                self.b.ins().call(self.strings.free, &[v]);
                let zero = self.b.ins().iconst(I64, 0);
                self.b.def_var(self.vars[*l], zero);
            }
            Inst::ListNew(d, width) => {
                let w = self.b.ins().iconst(I64, *width as i64);
                let v = self.list_call(L_NEW, &[w]);
                self.b.def_var(self.vars[*d], v.unwrap());
            }
            // A List's first fields are read here, not through the runtime (`runtime/kova.rs` `List`).
            // 0 = a List emptied by a move: its helper (`Drop`) still asks its length.
            Inst::ListLength(d, l) => {
                let l = self.read(*l);
                let (full, next) = (self.b.create_block(), self.b.create_block());
                let length = self.b.append_block_param(next, I64);
                let zero = self.b.ins().iconst(I64, 0);
                self.b.ins().brif(l, full, &[], next, &[BlockArg::Value(zero)]);
                self.b.switch_to_block(full);
                let v = self.b.ins().load(I64, MemFlagsData::trusted(), l, 0);
                self.b.ins().jump(next, &[BlockArg::Value(v)]);
                self.b.switch_to_block(next);
                self.b.def_var(self.vars[*d], length);
            }
            Inst::FaultIf(c, f, loc) => {
                let c = self.read(*c);
                self.fault_if(c, *f, *loc);
            }
            Inst::ListCheck(l, i, loc) => {
                let (l, i) = (self.read(*l), self.read(*i));
                let length = self.b.ins().load(I64, MemFlagsData::trusted(), l, 0);
                let (outside, next) = (self.b.create_block(), self.b.create_block());
                self.b.set_cold_block(outside);
                // Unsigned: a negative index is a huge number.
                let far = self.b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, i, length);
                self.b.ins().brif(far, outside, &[], next, &[]);
                self.b.switch_to_block(outside);
                let line = self.b.ins().iconst(I64, loc.packed());
                let col = self.b.ins().iconst(I64, loc.col as i64);
                self.list_call(L_CHECK, &[l, i, line, col]);
                self.b.ins().jump(next, &[]);
                self.b.switch_to_block(next);
            }
            Inst::ListLoad(d, _, _, _, _) if self.unread[*d] => {}
            Inst::ListLoad(d, l, i, k, width) if *width > 1 => {
                // Slots of at least two words: never `List.small`, no test.
                let (l, i) = (self.read(*l), self.read(*i));
                let data = self.b.ins().load(I64, MemFlagsData::trusted(), l, 8);
                let at = self.list_slot(l, data, i, *k, *width);
                let mut v = self.b.ins().load(I64, MemFlagsData::trusted(), at, 0);
                if self.types[*d] == Scalar::Float {
                    v = self.b.ins().bitcast(F64, MemFlagsData::new(), v);
                }
                self.b.def_var(self.vars[*d], v);
            }
            Inst::ListStore(l, i, k, value, width) if *width > 1 => {
                let (l, i) = (self.read(*l), self.read(*i));
                let mut v = self.read(*value);
                if self.types[*value] == Scalar::Float {
                    v = self.b.ins().bitcast(I64, MemFlagsData::new(), v);
                }
                let data = self.b.ins().load(I64, MemFlagsData::trusted(), l, 8);
                let at = self.list_slot(l, data, i, *k, *width);
                self.b.ins().store(MemFlagsData::trusted(), v, at, 0);
            }
            Inst::ListLoad(d, l, i, k, width) => {
                let (l, i) = (self.read(*l), self.read(*i));
                let (fast, bytes, next) = (self.b.create_block(), self.b.create_block(), self.b.create_block());
                let mut v = self.b.append_block_param(next, I64);
                let data = self.b.ins().load(I64, MemFlagsData::trusted(), l, 8);
                self.b.ins().brif(data, fast, &[], bytes, &[]);
                self.b.switch_to_block(fast);
                let at = self.list_slot(l, data, i, *k, *width);
                let read = self.b.ins().load(I64, MemFlagsData::trusted(), at, 0);
                self.b.ins().jump(next, &[BlockArg::Value(read)]);
                // One byte each (`List.small`): the pointer is never null here, a List without
                // slots always has it.
                self.b.switch_to_block(bytes);
                let start = self.b.ins().load(I64, MemFlagsData::trusted(), l, 24);
                let at = self.b.ins().iadd(start, i);
                let read = self.b.ins().uload8(I64, MemFlagsData::trusted(), at, 0);
                self.b.ins().jump(next, &[BlockArg::Value(read)]);
                self.b.switch_to_block(next);
                if self.types[*d] == Scalar::Float {
                    v = self.b.ins().bitcast(F64, MemFlagsData::new(), v);
                }
                self.b.def_var(self.vars[*d], v);
            }
            Inst::ListStore(l, i, k, value, width) => {
                let (l, i) = (self.read(*l), self.read(*i));
                let mut v = self.read(*value);
                if self.types[*value] == Scalar::Float {
                    v = self.b.ins().bitcast(I64, MemFlagsData::new(), v);
                }
                let (fast, bytes, one, wide, next) = (self.b.create_block(), self.b.create_block(), self.b.create_block(), self.b.create_block(), self.b.create_block());
                self.b.set_cold_block(wide);
                let data = self.b.ins().load(I64, MemFlagsData::trusted(), l, 8);
                self.b.ins().brif(data, fast, &[], bytes, &[]);
                self.b.switch_to_block(fast);
                let at = self.list_slot(l, data, i, *k, *width);
                self.b.ins().store(MemFlagsData::trusted(), v, at, 0);
                self.b.ins().jump(next, &[]);
                // A value that needs more than one byte turns the List into slots.
                self.b.switch_to_block(bytes);
                let fits = self.b.ins().icmp_imm_u(IntCC::UnsignedLessThan, v, 256);
                self.b.ins().brif(fits, one, &[], wide, &[]);
                self.b.switch_to_block(one);
                let start = self.b.ins().load(I64, MemFlagsData::trusted(), l, 24);
                let at = self.b.ins().iadd(start, i);
                self.b.ins().istore8(MemFlagsData::trusted(), v, at, 0);
                self.b.ins().jump(next, &[]);
                self.b.switch_to_block(wide);
                let k = self.b.ins().iconst(I64, *k as i64);
                self.list_call(L_STORE, &[l, i, k, v]);
                self.b.ins().jump(next, &[]);
                self.b.switch_to_block(next);
            }
            Inst::ListGrow(d, l) => {
                let l = self.read(*l);
                let v = self.list_call(L_GROW, &[l]);
                self.b.def_var(self.vars[*d], v.unwrap());
            }
            Inst::ListRemove(l, i) => {
                let (l, i) = (self.read(*l), self.read(*i));
                self.list_call(L_REMOVE, &[l, i]);
            }
            Inst::ListIndex(d, l) => {
                let l = self.read(*l);
                let v = self.list_call(L_INDEX, &[l]).unwrap();
                self.b.def_var(self.vars[*d], v);
            }
            Inst::ListSetIndex(l, v) => {
                let (l, v) = (self.read(*l), self.read(*v));
                self.list_call(L_SET_INDEX, &[l, v]);
            }
            // Like `interp::mix`.
            Inst::Mix(d, a, b) => {
                let (a, b) = (self.read(*a), self.read(*b));
                let mut x = self.b.ins().bxor(a, b);
                for (shift, times) in [(30, 0xbf58476d1ce4e5b9u64 as i64), (27, 0x94d049bb133111ebu64 as i64)] {
                    let high = self.b.ins().ushr_imm_u(x, shift);
                    let y = self.b.ins().bxor(x, high);
                    x = self.b.ins().imul_imm_u(y, times);
                }
                let high = self.b.ins().ushr_imm_u(x, 31);
                let x = self.b.ins().bxor(x, high);
                let v = self.b.ins().ushr_imm_u(x, 1);
                self.b.def_var(self.vars[*d], v);
            }
            Inst::ListFree(l) => {
                let v = self.read(*l);
                self.list_call(L_FREE, &[v]);
                let zero = self.b.ins().iconst(I64, 0);
                self.b.def_var(self.vars[*l], zero);
            }
            Inst::Print { value, show, newline } => {
                let (v, show) = self.value_and_show(*value, *show);
                let newline = self.b.ins().iconst(I64, *newline as i64);
                self.b.ins().call(rt_print, &[v, show, newline]);
            }
            Inst::Line(..) => {}
            Inst::Threads(_) => {}
            Inst::Exit(code) => {
                let code = self.read(*code);
                self.b.ins().call(self.fail.exit, &[code]);
            }
            Inst::Fail(pieces) => {
                for m in pieces {
                    let t = match m {
                        Piece::Value(l, show) => {
                            let (v, show) = self.value_and_show(*l, *show);
                            self.b.ins().call(self.fail.write_value, &[v, show]);
                            continue;
                        }
                        Piece::Label(k) => {
                            let i = self.b.ins().iconst(I64, runtime_text(k));
                            self.b.ins().call(self.fail.write_label, &[i]);
                            continue;
                        }
                        Piece::Text(t) => t,
                        Piece::File(i) => &self.fail.files[*i],
                    };
                    let address = self.b.ins().symbol_value(I64, self.fail.texts[t]);
                    let n = self.b.ins().iconst(I64, t.len() as i64);
                    self.b.ins().call(self.fail.write_text, &[address, n]);
                }
                self.b.ins().call(self.fail.stop, &[]);
            }
        }
    }

    /// Calls the List function `k` of `LIST_FUNCTIONS`; its result, if it has one.
    fn list_call(&mut self, k: usize, args: &[Value]) -> Option<Value> {
        let call = self.b.ins().call(self.lists[k], args);
        self.b.inst_results(call).first().copied()
    }

    /// A slot and its display kind, ready for the runtime.
    fn value_and_show(&mut self, l: Local, show: Show) -> (Value, Value) {
        let mut v = self.read(l);
        if show == Show::Float {
            // The runtime receives the 64 bits of the Float in an integer.
            v = self.b.ins().bitcast(I64, MemFlagsData::new(), v);
        }
        (v, self.b.ins().func_addr(I64, self.strings.shows[show as usize]))
    }

    /// Same rules as `interp::compute_float`.
    fn float_op(&mut self, op: Op, a: Value, b: Value, loc: Loc) -> Value {
        let compare = |g: &mut Self, cc: FloatCC| {
            let c = g.b.ins().fcmp(cc, a, b);
            g.b.ins().uextend(I64, c)
        };
        match op {
            Op::Plus => self.b.ins().fadd(a, b),
            Op::Minus => self.b.ins().fsub(a, b),
            Op::Times => self.b.ins().fmul(a, b),
            Op::Div => {
                // A divisor written in the program (`x / 3.0`) is known: no test, no spill around it.
                let known = self.b.func.dfg.value_def(b).inst().and_then(|i| match self.b.func.dfg.insts[i] {
                    InstructionData::UnaryIeee64 { imm, .. } => Some(f64::from_bits(imm.bits()) != 0.0),
                    _ => None,
                });
                if known != Some(true) {
                    let zero = self.b.ins().f64const(0.0);
                    let by_zero = self.b.ins().fcmp(FloatCC::Equal, b, zero); // true for -0.0 too
                    self.fault_if(by_zero, Fault::DivisionByZero, loc);
                }
                self.b.ins().fdiv(a, b)
            }
            Op::Eq => compare(self, FloatCC::Equal),
            Op::Ne => compare(self, FloatCC::NotEqual), // true for NaN, as in Rust
            Op::Lt => compare(self, FloatCC::LessThan),
            Op::Le => compare(self, FloatCC::LessThanOrEqual),
            Op::Gt => compare(self, FloatCC::GreaterThan),
            Op::Ge => compare(self, FloatCC::GreaterThanOrEqual),
            Op::Rem | Op::BitOr | Op::BitXor | Op::BitAnd | Op::ShiftLeft | Op::ShiftRight => unreachable!("refused on Floats by the type checker"),
        }
    }

    /// Same rules as `interp::compute`.
    fn int_op(&mut self, op: Op, a: Value, b: Value, loc: Loc) -> Value {
        let compare = |g: &mut Self, cc: IntCC| {
            let c = g.b.ins().icmp(cc, a, b);
            g.b.ins().uextend(I64, c)
        };
        match op {
            Op::Plus | Op::Minus | Op::Times => {
                let ins = self.b.ins();
                let (v, overflow) = match op {
                    Op::Plus => ins.sadd_overflow(a, b),
                    Op::Minus => ins.ssub_overflow(a, b),
                    _ => ins.smul_overflow(a, b),
                };
                self.fault_if(overflow, Fault::Overflow, loc);
                v
            }
            Op::Div | Op::Rem => {
                let zero = self.b.ins().icmp_imm_s(IntCC::Equal, b, 0);
                self.fault_if(zero, Fault::DivisionByZero, loc);
                let minus_one = self.b.ins().icmp_imm_s(IntCC::Equal, b, -1);
                if op == Op::Div {
                    // -9223372036854775808 / -1 doesn't fit in an Int.
                    let min = self.b.ins().icmp_imm_s(IntCC::Equal, a, i64::MIN);
                    let overflow = self.b.ins().band(min, minus_one);
                    self.fault_if(overflow, Fault::Overflow, loc);
                    self.b.ins().sdiv(a, b)
                } else {
                    // x % -1 = x % 1 = 0; avoids MIN % -1, which crashes the processor.
                    let one = self.b.ins().iconst(I64, 1);
                    let b = self.b.ins().select(minus_one, one, b);
                    self.b.ins().srem(a, b)
                }
            }
            Op::BitOr => self.b.ins().bor(a, b),
            Op::BitXor => self.b.ins().bxor(a, b),
            Op::BitAnd => self.b.ins().band(a, b),
            Op::ShiftLeft | Op::ShiftRight => {
                let outside = self.b.ins().icmp_imm_u(IntCC::UnsignedGreaterThan, b, 63);
                self.fault_if(outside, Fault::Shift, loc);
                if op == Op::ShiftLeft { self.b.ins().ishl(a, b) } else { self.b.ins().sshr(a, b) }
            }
            Op::Eq => compare(self, IntCC::Equal),
            Op::Ne => compare(self, IntCC::NotEqual),
            Op::Lt => compare(self, IntCC::SignedLessThan),
            Op::Le => compare(self, IntCC::SignedLessThanOrEqual),
            Op::Gt => compare(self, IntCC::SignedGreaterThan),
            Op::Ge => compare(self, IntCC::SignedGreaterThanOrEqual),
        }
    }
}
