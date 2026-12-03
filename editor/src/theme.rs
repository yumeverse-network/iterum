use imgui::Context;

pub fn apply(ctx: &mut Context) {
    let style = ctx.style_mut();

    // Border radius
    style.window_rounding = 0.0;
    style.child_rounding = 16.0;
    style.frame_rounding = 5.0;
    style.popup_rounding = 6.0;
    style.scrollbar_rounding = 6.0;
    style.grab_rounding = 5.0;
    style.tab_rounding = 5.0;

    // Padding
}