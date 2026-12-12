#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use freya::prelude::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app)))
}

fn app() -> impl IntoElement {
    let mut selected_item = use_state(|| 1);

    rect().horizontal().padding(20.).child(
        Select::new()
            .selected_item(format!("Item {}", selected_item()))
            .child(
                ScrollView::new()
                    .width(Size::px(160.))
                    .height(Size::px(240.))
                    .children((1..=20).map(|item| {
                        MenuItem::new()
                            .selected(selected_item() == item)
                            .on_press(move |_| selected_item.set(item))
                            .child(format!("Item {item}"))
                    })),
            ),
    )
}
