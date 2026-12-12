//! `m_argv.c`: the program's command line.
//!
//! C keeps `myargc` and `myargv` as file globals and hands `myargv[i]` out
//! as a `char *`; here they are the fields of [`Argv`] and the arguments are
//! owned `String`s. `LoadResponseFile` is empty because doomgeneric builds
//! with `ORIGCODE` undefined (config.h), which puts its whole body inside
//! `#if ORIGCODE`; [`Argv::m_find_response_file`] still scans for `@`
//! prefixed arguments and calls it, exactly as the C does.

use crate::m_config::DIR_SEPARATOR;

/// `MAXARGVS` (m_argv.c).
pub const MAXARGVS: i32 = 100;

/// `myargc` / `myargv`.
#[derive(Default, Clone)]
pub struct Argv {
    /// `myargc`.
    pub myargc: i32,
    /// `myargv`: `myargv[0]` is the executable name.
    pub myargv: Vec<String>,
}

impl Argv {
    /// `M_CheckParmWithArgs`: the argument number of `check` when it occurs
    /// with at least `num_args` further arguments after it, else 0.
    pub fn m_check_parm_with_args(&self, check: &str, num_args: i32) -> i32 {
        let mut i = 1;
        while i < self.myargc.wrapping_sub(num_args) {
            let arg = match self.myargv.get(i as usize) {
                Some(arg) => arg,
                None => return 0,
            };
            if arg.eq_ignore_ascii_case(check) {
                return i;
            }
            i = i.wrapping_add(1);
        }
        0
    }

    /// `M_ParmExists`.
    pub fn m_parm_exists(&self, check: &str) -> bool {
        self.m_check_parm(check) != 0
    }

    /// `M_CheckParm`.
    pub fn m_check_parm(&self, check: &str) -> i32 {
        self.m_check_parm_with_args(check, 0)
    }

    /// `LoadResponseFile`: empty, the whole body is inside `#if ORIGCODE`.
    pub fn load_response_file(&mut self, _argv_index: i32) {}

    /// `M_FindResponseFile`.
    pub fn m_find_response_file(&mut self) {
        let mut i = 1;
        while i < self.myargc {
            let is_response = match self.myargv.get(i as usize) {
                Some(arg) => arg.starts_with('@'),
                None => false,
            };
            if is_response {
                self.load_response_file(i);
            }
            i = i.wrapping_add(1);
        }
    }

    /// `M_GetExecutableName`: `myargv[0]` after the last directory
    /// separator. C reads `myargv[0]` unconditionally, so an empty `myargv`
    /// has no defined answer; the empty string keeps the caller alive.
    pub fn m_get_executable_name(&self) -> &str {
        let name = match self.myargv.first() {
            Some(name) => name.as_str(),
            None => return "",
        };
        match name.rfind(DIR_SEPARATOR) {
            Some(sep) => &name[(sep + DIR_SEPARATOR.len_utf8())..],
            None => name,
        }
    }
}