//! `i_system.c`: the parts of the machine abstraction that are not
//! `DG_*` calls.

use crate::engine::Engine;

/// An `atexit_func_t`.
pub type ExitFunc = fn(&mut Engine);

/// `I_PrintBanner`: the message centred under a 35-column gutter.
pub fn i_print_banner(msg: &str) {
    let spaces = 35i32.wrapping_sub((msg.len() as i32) / 2).max(0) as usize;
    println!("{}{msg}", " ".repeat(spaces));
}

/// `I_PrintDivider`.
pub fn i_print_divider() {
    println!("---------------------------------------------------------------");
}

/// `I_Quit`: run the `I_AtExit` list, then stop.
pub fn i_quit(eng: &mut Engine) -> ! {
    let funcs = eng.exit_funcs.clone();
    for (func, run_on_error) in funcs {
        if run_on_error {
            func(eng);
        }
    }
    std::process::exit(1);
}
