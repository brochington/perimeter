//! Run with cargo run --example smoke. Save a frame and verify the yellow spindle.
use bevy::{
    diagnostic::FrameCount,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};

fn main() {
    perimeter::app().add_systems(Update, capture).run();
}

fn capture(frame: Res<FrameCount>, mut commands: Commands) {
    if frame.0 == 45 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk("target/native.png"))
            .observe(
                |shot: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    let image = &shot.image;
                    let color = image
                        .get_color_at(image.width() / 2, image.height() / 2)
                        .unwrap()
                        .to_srgba();
                    assert!(
                        color.red > 0.8 && color.green > 0.6 && color.blue < 0.8,
                        "Missing spindle: {color:?}"
                    );
                    exit.write(AppExit::Success);
                },
            );
    }
    assert!(frame.0 < 600, "Timed out waiting for GPU capture");
}
