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

/// `I_PrintStartupBanner`.
pub fn i_print_startup_banner(gamedescription: &str) {
    i_print_divider();
    i_print_banner(gamedescription);
    i_print_divider();

    println!(
        " {} is free software, covered by the GNU General Public\n\
         License.  There is NO warranty; not even for MERCHANTABILITY or FITNESS\n\
         FOR A PARTICULAR PURPOSE. You are welcome to change and distribute\n\
         copies under certain conditions. See the source for more information.",
        PACKAGE_NAME
    );

    i_print_divider();
}

/// `PACKAGE_NAME` (config.h).
pub const PACKAGE_NAME: &str = "Doom Generic";

/// `I_CheckIsScreensaver`: doomgeneric never sets `screensaver_mode` from
/// the command line, so this is a no-op.
pub fn i_check_is_screensaver(_eng: &mut Engine) {}

/// `I_InitTimer`: SDL only, so a no-op here.
pub fn i_init_timer(_eng: &mut Engine) {}

/// `I_InitJoystick`: SDL only, so a no-op here.
pub fn i_init_joystick(_eng: &mut Engine) {}

/// `I_BindJoystickVariables` (i_joystick.c).
pub fn i_bind_joystick_variables(eng: &mut Engine) {
    use crate::m_config::{
        m_bind_variable, m_snprintf, Location, SnprintfArg, NUM_VIRTUAL_BUTTONS,
    };

    m_bind_variable(eng, "use_joystick", Location::UseJoystick);
    m_bind_variable(eng, "joystick_index", Location::JoystickIndex);
    m_bind_variable(eng, "joystick_x_axis", Location::JoystickXAxis);
    m_bind_variable(eng, "joystick_y_axis", Location::JoystickYAxis);
    m_bind_variable(eng, "joystick_strafe_axis", Location::JoystickStrafeAxis);
    m_bind_variable(eng, "joystick_x_invert", Location::JoystickXInvert);
    m_bind_variable(eng, "joystick_y_invert", Location::JoystickYInvert);
    m_bind_variable(
        eng,
        "joystick_strafe_invert",
        Location::JoystickStrafeInvert,
    );

    let mut name = [0u8; 32];
    for i in 0..NUM_VIRTUAL_BUTTONS {
        let written =
            m_snprintf(&mut name, "joystick_physical_button%i", &[SnprintfArg::Int(i as i32)]);
        let name = String::from_utf8_lossy(&name[..written.max(0) as usize]).into_owned();
        m_bind_variable(eng, &name, Location::JoystickPhysicalButton(i));
    }
}

/// `I_DisplayFPSDots`: empty in doomgeneric.
pub fn i_display_fps_dots(_eng: &mut Engine, _dots_on: bool) {}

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
