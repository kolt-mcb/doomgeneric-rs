//! `i_endoom.c`: the text mode ENDOOM screen shown when the game quits.
//!
//! Both bodies are compiled out here: `ORIGCODE` is undefined in `config.h`
//! and the build is not `__DJGPP__`, so `I_Endoom` is the empty function the
//! preprocessor leaves behind. `D_Endoom` still caches the ENDOOM lump and
//! calls through, so the no-op is kept rather than deleted.

/// `I_Endoom`: nothing to do, see the module comment.
pub fn i_endoom(_endoom_data: &[u8]) {}
