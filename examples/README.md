# Examples

Run one from the repository root:

```shell
cargo run --example <name>
```

Or with the repo `justfile`:

```shell
just e <name>
```

Make sure the development setup is ready and the git submodules are initialized,
as explained in the [root README](../README.md).

## Animation

| Example | Description |
| --- | --- |
| [`animation_color`](./animation_color.rs) | A full-size rect animates its background color with `AnimColor`, with Start and Reverse buttons. |
| [`animation_infinity`](./animation_infinity.rs) | A rect automatically cycles its background color with `AnimColor` and reverses each cycle. |
| [`animation_portal`](./animation_portal.rs) | Cards open into a `Popup` through animated `Portal`s. |
| [`animation_position`](./animation_position.rs) | A blue square moves horizontally with `AnimNum`, controlled by Start and Reverse buttons. |
| [`animation_router`](./animation_router.rs) | Animated route transitions with `FloatingTab` and `Link`. |
| [`animation_sequential`](./animation_sequential.rs) | Runs several `AnimNum` animations in sequence. |
| [`animation_transition`](./animation_transition.rs) | The window background animates to a new random color when Random is pressed. |
| [`animation_virtual_scrollview`](./animation_virtual_scrollview.rs) | A `VirtualScrollView` whose items slide in from the right as they are created. |

## Components

| Example | Description |
| --- | --- |
| [`component_accordion`](./component_accordion.rs) | Three `Click to expand!` headers that reveal Lorem ipsum text. |
| [`component_attached`](./component_attached.rs) | A Toggle button reveals an attached button below it. |
| [`component_button`](./component_button.rs) | A grid of normal, filled, outline, flat, expanded and compact buttons, plus disabled ones. |
| [`component_calendar`](./component_calendar.rs) | Month calendar with navigation using `CalendarMonth` and `CalendarGrid`. |
| [`component_card`](./component_card.rs) | Filled and outline `Card` variants, including compact, hoverable and clickable states. |
| [`component_checkbox`](./component_checkbox.rs) | Three `Tile`s with `Checkbox`es of increasing size that toggle when clicked. |
| [`component_chip`](./component_chip.rs) | Two rows of `Chip` labels with toggleable selection and disabled states. |
| [`component_color_picker`](./component_color_picker.rs) | A `ColorPicker` that updates a color and shows its RGB value below. |
| [`component_combobox`](./component_combobox.rs) | Editable combo box with suggestions and a placeholder. |
| [`component_context_menu`](./component_context_menu.rs) | An Open button toggles a menu with nested Options and Other Options submenus. |
| [`component_controlled_scrollview`](./component_controlled_scrollview.rs) | Two `ScrollView`s sharing one `use_scroll_controller` so they scroll together. |
| [`component_docking`](./component_docking.rs) | Draggable tabs move between docked panels or split a panel, with New tab and Close tab buttons. |
| [`component_drag_drop`](./component_drag_drop.rs) | Drag the green square between three drop zones. |
| [`component_draggable_canvas`](./component_draggable_canvas.rs) | Draggable and resizable items on a canvas. |
| [`component_floating_tab`](./component_floating_tab.rs) | Home and Settings pages with a bottom bar of floating tabs. |
| [`component_gif`](./component_gif.rs) | Three `GifViewer`s loading the same GIF from a URL, a file path and embedded bytes. |
| [`component_image_viewer`](./component_image_viewer.rs) | Four `ImageViewer`s from URL, file path, embedded bytes, and a broken source with an error renderer. |
| [`component_image_viewer_decode_size`](./component_image_viewer_decode_size.rs) | An `ImageViewer` switching between `DecodeMode` presets with buttons. |
| [`component_image_viewer_dynamic`](./component_image_viewer_dynamic.rs) | Loads an image dynamically and shows a `Skeleton` meanwhile. |
| [`component_input`](./component_input.rs) | Enabled and disabled `Input`s showing normal, filled, flat, expanded and compact styles. |
| [`component_input_form`](./component_input_form.rs) | Password `Input` with a lock icon and an eye button toggling visibility. |
| [`component_input_multiline`](./component_input_multiline.rs) | A multiline `Input` with a placeholder and a fixed 300x150 size. |
| [`component_input_validation`](./component_input_validation.rs) | An `Input` using `on_validate` with colored helper text for length and character rules. |
| [`component_lazy`](./component_lazy.rs) | Lazy loaded items inside a `ScrollView`. |
| [`component_loaders`](./component_loaders.rs) | A centered spinning `CircularLoader`. |
| [`component_markdown`](./component_markdown.rs) | `MarkdownViewer` rendering headings, lists, tables and Rust code with custom inline badge and counter elements. |
| [`component_menu`](./component_menu.rs) | An `Attached` button opens a `Menu` of `MenuButton` items and nested `SubMenu`s. |
| [`component_menu_checkbox`](./component_menu_checkbox.rs) | Attached View menu with checkbox items for toolbar, sidebar and status bar. |
| [`component_overflowed_content`](./component_overflowed_content.rs) | Truncated and overflowing content in RTL and LTR. |
| [`component_popup`](./component_popup.rs) | Popup with title, content and buttons. |
| [`component_portal`](./component_portal.rs) | A grid of numbered squares using `Portal` that animate when Shuffle, Order, Reverse, Increase or Decrease is pressed. |
| [`component_progressbar`](./component_progressbar.rs) | Click the window to set the `ProgressBar` to a new random percentage. |
| [`component_radio_item`](./component_radio_item.rs) | Three `Tile`s with `RadioItem`s in three sizes sharing one toggle state. |
| [`component_resizable_container`](./component_resizable_container.rs) | Nested `ResizableContainer`s with 250px and 50% panels and buttons to add or remove inner panels. |
| [`component_resizable_panel_controller`](./component_resizable_panel_controller.rs) | Two 50% panels resized by dragging, with a Reset sizes button restoring them. |
| [`component_ripple`](./component_ripple.rs) | Click a button or the purple tile to see the Material Design ripple. |
| [`component_scrollview`](./component_scrollview.rs) | Two `ScrollView`s: a vertical list of orange rows and a horizontal one with always-visible scrollbars. |
| [`component_scrollview_auto`](./component_scrollview_auto.rs) | A `ScrollView` sized by its content but capped at half the window height with `max_height`. |
| [`component_scrollview_custom_bar`](./component_scrollview_custom_bar.rs) | A `ScrollView` with a custom-styled scrollbar. |
| [`component_segmented_button`](./component_segmented_button.rs) | A `SegmentedButton` of four `ButtonSegment`s that toggles a multi-selection shown below. |
| [`component_select`](./component_select.rs) | Dropdown that switches the selected language between Rust, Turbofish and Crabs. |
| [`component_selectable_text`](./component_selectable_text.rs) | `SelectableText` with an inline image and button. |
| [`component_sidebar`](./component_sidebar.rs) | Sidebar navigation with `SideBarItem` and `Link`. |
| [`component_skeleton`](./component_skeleton.rs) | Two shimmering `Skeleton` placeholders that swap to real content when a button toggles loading. |
| [`component_slider`](./component_slider.rs) | Horizontal, vertical and disabled `Slider`s plus a 25% stepped one, each showing its percentage. |
| [`component_svg_viewer`](./component_svg_viewer.rs) | A 300x300 `SvgViewer` rendering ferris.svg in black with async rasterization enabled. |
| [`component_switch`](./component_switch.rs) | Four `Switch`es sharing one state: normal, disabled, expanded, and expanded plus disabled. |
| [`component_table`](./component_table.rs) | Table with sortable rows and scrolling. |
| [`component_table_virtual`](./component_table_virtual.rs) | A sortable `Table` whose rows render in a `VirtualScrollView` as fixed 35px rows. |
| [`component_tooltip`](./component_tooltip.rs) | Buttons showing tooltips on all four sides plus a custom tooltip. |
| [`component_virtual_scrollview`](./component_virtual_scrollview.rs) | A vertical `VirtualScrollView` of 300 fixed rows and a horizontal one with alternating 140 and 80px items. |
| [`component_virtual_scrollview_auto`](./component_virtual_scrollview_auto.rs) | A `VirtualScrollView` that sizes its own height between `min_height` and `max_height`, with Increase and Decrease buttons. |
| [`component_virtual_scrollview_infinite`](./component_virtual_scrollview_infinite.rs) | More rows load as you scroll to the last item. |

## Features

| Example | Description |
| --- | --- |
| [`feature_a11y_grouping`](./feature_a11y_grouping.rs) | Two accessibility focus groups of items, navigated with Tab and arrow keys. |
| [`feature_background_tasks`](./feature_background_tasks.rs) | A background task launches and closes a window every second. |
| [`feature_clipboard`](./feature_clipboard.rs) | Copy input text, then paste text or file paths using async `Clipboard` calls. |
| [`feature_code_editor`](./feature_code_editor.rs) | A Rust code editor with syntax highlighting. |
| [`feature_controlled_focus`](./feature_controlled_focus.rs) | First, Previous, Next and Last buttons move focus across fruit rows via `request_focus`. |
| [`feature_crash`](./feature_crash.rs) | A single button panics on press with an intentional `panic!` message. |
| [`feature_cursor`](./feature_cursor.rs) | Hover targets showing pointer and grab cursors, plus one with a hidden cursor. |
| [`feature_custom_event_loop`](./feature_custom_event_loop.rs) | Launches Freya with a custom winit event loop. |
| [`feature_debug`](./feature_debug.rs) | A button and a rectangle with `.debug()`, which draws a red border only in debug builds. |
| [`feature_element`](./feature_element.rs) | A custom `ElementExt` rounded rect drawn with Skia, recolored by Increase and Decrease buttons. |
| [`feature_embedded`](./feature_embedded.rs) | Renders six frames headlessly from `freya_core` and writes each one to a PNG file. |
| [`feature_events_combos`](./feature_events_combos.rs) | Counts single, double, triple and quadruple presses with `EventsCombos` and shows progress dots. |
| [`feature_font`](./feature_font.rs) | Default, startup-embedded and dynamically loaded fonts from one bundled OTF file. |
| [`feature_hover`](./feature_hover.rs) | A full-window panel switches background color on pointer enter and leave. |
| [`feature_i18n`](./feature_i18n.rs) | English and Spanish FTL locales switched at runtime with `use_init_i18n` and `t!`. |
| [`feature_icons`](./feature_icons.rs) | Three Lucide icons in `SvgViewer` with different tint and stroke width. |
| [`feature_inlined_text_elements`](./feature_inlined_text_elements.rs) | Inline images, links and buttons inside text. |
| [`feature_layer`](./feature_layer.rs) | Five overlapping absolute rects showing `layer` values, overlay and overlay levels. |
| [`feature_material_design`](./feature_material_design.rs) | Material Design ripple button, context menu, floating tabs and sidebar items. |
| [`feature_multi_monitor`](./feature_multi_monitor.rs) | Opens a window on each monitor showing its name, resolution and position. |
| [`feature_multi_window`](./feature_multi_window.rs) | Open child windows that share a global counter with an Increase button. |
| [`feature_multi_window_i18n`](./feature_multi_window_i18n.rs) | Two windows share a global i18n, with buttons switching English and Spanish. |
| [`feature_multi_window_queries`](./feature_multi_window_queries.rs) | A query shown in one window and invalidated from a second window. |
| [`feature_multi_window_radio`](./feature_multi_window_radio.rs) | A counter with Increase and Open another window buttons sharing radio state. |
| [`feature_multi_window_router`](./feature_multi_window_router.rs) | Router shared across windows, so route changes apply to every open window. |
| [`feature_platform_drag_drop`](./feature_platform_drag_drop.rs) | Drag a text card onto a drop zone or another app, reading dropped text and files. |
| [`feature_plot_3d`](./feature_plot_3d.rs) | Cursor-driven 3D surface and line chart rendered with `PlotSkiaBackend`. |
| [`feature_render_callback`](./feature_render_callback.rs) | Click to move a Skia circle and change its color and the text color with `RenderCallback`. |
| [`feature_router`](./feature_router.rs) | Home and Settings routes under a shared layout, switched with replace buttons. |
| [`feature_router_complex`](./feature_router_complex.rs) | Nested layouts, route params, links, active route tabs and back navigation. |
| [`feature_scroll_to_focus`](./feature_scroll_to_focus.rs) | Nested horizontal scroll views that scroll focused buttons into view. |
| [`feature_secondary_press`](./feature_secondary_press.rs) | Right-click a label to open a context menu that copies text. |
| [`feature_snapshot`](./feature_snapshot.rs) | Write two snapshots to PNG, clicking an accessibility-named element in between. |
| [`feature_struct_component`](./feature_struct_component.rs) | Implement `App` on a struct and launch it with `WindowConfig::new_app`. |
| [`feature_terminal`](./feature_terminal.rs) | Interactive bash PTY terminal with mouse selection, wheel, clipboard and links. |
| [`feature_terminal_canvas`](./feature_terminal_canvas.rs) | Add, drag, resize and close multiple terminal panels on a draggable canvas. |
| [`feature_terminal_custom`](./feature_terminal_custom.rs) | A custom `TerminalBackend` echo shell with help, clear and exit commands. |
| [`feature_testing`](./feature_testing.rs) | Headless `TestingRunner` clicks, asserts the counter and writes a PNG. |
| [`feature_titlebar`](./feature_titlebar.rs) | Undecorated window with a custom draggable titlebar and window control buttons. |
| [`feature_transform`](./feature_transform.rs) | Offset, scale and rotate a rect, also setting its transform origin. |
| [`feature_transparent_window`](./feature_transparent_window.rs) | Undecorated window with a transparent background showing a clickable counter. |

## State

| Example | Description |
| --- | --- |
| [`state_local`](./state_local.rs) | Three buttons, each keeping its own local counter with `use_state`. |
| [`state_mutation`](./state_mutation.rs) | Sets a user name with `use_mutation`, then refetches the `use_query` data. |
| [`state_passed`](./state_passed.rs) | One `State<i32>` passed to three child buttons that increment the same value. |
| [`state_query`](./state_query.rs) | Loads a user with `use_query` and offers a Refresh button. |
| [`state_radio`](./state_radio.rs) | Adds lists and items to a shared radio, each list updating on its own channel. |
| [`state_radio_derive_channel`](./state_radio_derive_channel.rs) | Rows with Add and Reset counters that update independently via `derive_channel`. |
| [`state_radio_slice`](./state_radio_slice.rs) | `slice` and `slice_mut` give independent count and name access to a radio store. |
| [`state_radio_thread`](./state_radio_thread.rs) | A background thread increments a global radio counter every second. |
| [`state_readable_writable`](./state_readable_writable.rs) | Clickable panels pass a radio slice as `Readable` and local state as `Writable`. |
| [`state_shared`](./state_shared.rs) | A counter shared with `use_provide_context`, with Increment, Decrement and Reset buttons. |

## Layout

| Example | Description |
| --- | --- |
| [`layout_absolute_position`](./layout_absolute_position.rs) | Fixed-size child pinned top-left and an auto-sized child pinned bottom-right. |
| [`layout_alignments`](./layout_alignments.rs) | Scrollable rows demonstrate each `main_align` option. |
| [`layout_content_fit`](./layout_content_fit.rs) | `Content::Fit` container whose children size to their content. |
| [`layout_content_flex`](./layout_content_flex.rs) | `Content::Flex` row where one child stretches with `Size::flex(1)`. |
| [`layout_content_wrap`](./layout_content_wrap.rs) | Five cards wrapping into rows with `Content::wrap` and `wrap_spacing`. |
| [`layout_visible_size`](./layout_visible_size.rs) | Clips a red box to half its inner height with `VisibleSize::inner_percent`. |

## Style

| Example | Description |
| --- | --- |
| [`style_blur`](./style_blur.rs) | A blurred background image with backdrop blur tiles at 5, 10 and 20 px. |
| [`style_gradients`](./style_gradients.rs) | Linear, radial and conic gradient panels. |
| [`style_mask`](./style_mask.rs) | A scrollable list masked by a vertical gradient that fades both edges. |
| [`style_shader_fill`](./style_shader_fill.rs) | Full-window animated RGB shader fill using `ShaderFill`. |
| [`style_shadow`](./style_shadow.rs) | An inset red shadow plus a box with two offset outer shadows. |

## Theme

| Example | Description |
| --- | --- |
| [`theme_color_accent`](./theme_color_accent.rs) | A `ColorPicker` sets the accent color used to derive Primary, Secondary and Tertiary. |
| [`theme_definition`](./theme_definition.rs) | Defining a custom component theme with `define_theme!`. |
| [`theme_preference`](./theme_preference.rs) | A button asks you to change the OS theme, and the window follows it. |
| [`theme_scales`](./theme_scales.rs) | Adjusts theme font, density, radius and icon scales with sliders. |
| [`theme_switcher`](./theme_switcher.rs) | A Switch toggles the window between light and dark themes. |

## Events

| Example | Description |
| --- | --- |
| [`event_on_sized`](./event_on_sized.rs) | Displays the window area and updates it while resizing. |
| [`event_on_visible`](./event_on_visible.rs) | Counts how many times a blue rect becomes visible while scrolling. |
| [`event_pointer_press_outside`](./event_pointer_press_outside.rs) | Counts presses that happen outside an element with `on_pointer_press_outside`. |
| [`event_propagation`](./event_propagation.rs) | Three nested colored rects log presses, and the innermost stops propagation. |

## Lifecycle

| Example | Description |
| --- | --- |
| [`lifecycle_async_spawn`](./lifecycle_async_spawn.rs) | Spawns a one second interval on mount and a two second task per press. |
| [`lifecycle_effect`](./lifecycle_effect.rs) | Logs the count to stdout with `use_side_effect` whenever the Increase button changes it. |
| [`lifecycle_future_task`](./lifecycle_future_task.rs) | Runs a one second future doubling a counter, with Restart and Increase buttons. |

## Windows

| Example | Description |
| --- | --- |
| [`window_customization`](./window_customization.rs) | Creates a transparent frameless centered window with cursor hit testing disabled. |
| [`window_icon`](./window_icon.rs) | Sets the window icon shown in the OS taskbar. |
| [`window_on_close`](./window_on_close.rs) | Close is intercepted, opening a confirm dialog with keep open and close buttons. |

## Floating panels

| Example | Description |
| --- | --- |
| [`floating_dock`](./floating_dock.rs) | Linux-only always-on-top dock showing pinned GNOME apps as clickable hoverable icons. |
| [`floating_panel`](./floating_panel.rs) | Always-on-top 800x56 panel with hoverable shortcut buttons like Home and Search. |

## Plugins

| Example | Description |
| --- | --- |
| [`plugin_borderless`](./plugin_borderless.rs) | Borderless rounded window with a custom titlebar drag area and close button. |
| [`plugin_metrics`](./plugin_metrics.rs) | Metrics overlay with buttons to toggle performance and stats over animated shapes. |
| [`plugin_platform_simulator`](./plugin_platform_simulator.rs) | Switch UI platforms with a dropdown and toggle mouse-to-touch simulation with Ctrl+Shift+T. |

## Text

| Example | Description |
| --- | --- |
| [`text_editing`](./text_editing.rs) | Single-paragraph editable text with cursor and selection handled through `use_editable` events. |
| [`text_styling`](./text_styling.rs) | Showcase of font sizes, weights, slants, spacing, decorations, shadows, alignment and overflow. |

## Integration

| Example | Description |
| --- | --- |
| [`integration_file_picker`](./integration_file_picker.rs) | Button opens an rfd dialog to pick a Rust file and shows its path. |
| [`integration_hotpath`](./integration_hotpath.rs) | Counter instrumented with hotpath profiling when the hotpath feature is enabled. |
| [`integration_tokio_spawn`](./integration_tokio_spawn.rs) | Runs a Tokio runtime and spawns a task that prints a message. |
| [`integration_tokio_watch`](./integration_tokio_watch.rs) | Displays a value sent every second through a Tokio watch channel. |

## Standalone

| Example | Description |
| --- | --- |
| [`accessibility`](./accessibility.rs) | Shows the focused accessibility id with two buttons. |
| [`color_brightness`](./color_brightness.rs) | Changes a color's red, green and blue channels with sliders and previews it. |
| [`counter`](./counter.rs) | Increment and decrement buttons updating a large number. |
| [`cursor_styles`](./cursor_styles.rs) | Shows Line, Block and Underline text cursor styles at different cursor indexes. |
| [`custom_scale_factor`](./custom_scale_factor.rs) | Adjusts the window scale factor with Increase, Decrease and Reset buttons. |
| [`hackernews`](./hackernews.rs) | Browses Hacker News stories fetched with `use_query`. |
| [`images_slideshow`](./images_slideshow.rs) | Scroll wheel selects one of three images whose widths animate on selection. |
| [`kanban`](./kanban.rs) | A kanban board with draggable cards and column animations. |
| [`learn_building_app`](./learn_building_app.rs) | Task manager with add, filter, complete and delete plus a remaining count. |
| [`lists`](./lists.rs) | Creates and removes keyed lists whose clickable elements add more rows. |
| [`log_visualizer`](./log_visualizer.rs) | Live scrolling log list fed with simulated messages. |
| [`massive`](./massive.rs) | Many `Switch` components for a rendering stress test. |
| [`overflow_clip`](./overflow_clip.rs) | Clips a larger 600px rectangle inside a 300px container with `Overflow::Clip`. |
| [`platform_state`](./platform_state.rs) | Prints the window root size read from `Platform::current_window()`. |
| [`shader_editor`](./shader_editor.rs) | Edits a Skia shader on the left and renders it live on the right. |
| [`website`](./website.rs) | The Freya website rebuilt as a Freya app. |

## Example crates

These live in their own folders because they use opt-in features.

| Example | Description |
| --- | --- |
| [`ai-chat`](./ai-chat) | Chat with an OpenAI model through rig, showing markdown replies and selectable messages. |
| [`android`](./android) | Android demo app with five routed tabs and animated route transitions. |
| [`component_video`](./component_video) | Video player with play, pause, seek and volume controls and a time label. |
| [`feature_camera`](./feature_camera) | Lists available cameras in a sidebar and shows the selected camera feed. |
| [`feature_html`](./feature_html) | Renders an HTML and CSS page with forms, links and inputs using Blitz. |
| [`feature_software_renderer`](./feature_software_renderer) | Displays a message in a window drawn by the CPU software renderer. |
| [`feature_tray`](./feature_tray) | Tray menu with Open, Toggle Visibility, Close All and Exit actions. |
| [`feature_tray_radio_state`](./feature_tray_radio_state) | Tray menu and window share a radio count through Increase and Decrease. |
| [`state_query_sqlite`](./state_query_sqlite) | SQLite todo list using queries plus add, toggle and delete mutations. |
| [`web`](./web) | Responsive multi-route showcase app with sidebar, dark mode and i18n. |
