//! Common command line code identifying the WAD files to load (w_main.c).

use crate::engine::Engine;

/// `W_ParseCommandLine` (w_main.c): load every PWAD named after `-file`.
/// Returns true if at least one file was added.
///
/// `FEATURE_WAD_MERGE` is undefined, so the `-merge` / `-nwtmerge` / `-af` /
/// `-as` / `-aa` blocks all compile out and `-file` is the only source of
/// extra lumps.
pub fn w_parse_command_line(eng: &mut Engine) -> bool {
    let mut modifiedgame = false;

    // Load the specified PWAD files.
    let mut p = eng.m_argv.m_check_parm_with_args("-file", 1);

    if p != 0 {
        // the parms after p are wadfile/lump names, until end of parms or
        // another - preceded parm
        modifiedgame = true; // homebrew levels

        loop {
            p = p.wrapping_add(1);

            if p == eng.m_argv.myargc {
                break;
            }

            let arg = eng.m_argv.myargv[p as usize].clone();

            if arg.starts_with('-') {
                break;
            }

            let filename = crate::d_iwad::d_try_find_wad_by_name(eng, &arg);

            println!(" adding {}", filename);
            eng.wads.add_file(&mut eng.zone, &filename).ok();
        }
    }

    modifiedgame
}