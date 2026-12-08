//! Tool palette and menu definitions. An entry with no command is shown disabled.

use crate::bitmap::Filter;
use crate::paths::PathOp;
use crate::model::{Align, Arrange, TextAlign, WebKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Pointer,
    Subselect,
    Crop,
    Scale,
    Skew,
    Distort,
    Eraser,
    Marquee,
    Lasso,
    Wand,
    Blur,
    Stamp,
    Freeform,
    Knife,
    Hotspot,
    Slice,
    Rect,
    Ellipse,
    Line,
    Pen,
    Pencil,
    Brush,
    Text,
    Eyedropper,
    Bucket,
    Hand,
    Zoom,
}

pub struct ToolSlot {
    pub label: &'static str,
    pub icon: &'static str,
    pub action: SlotAction,
}

#[derive(Clone, Copy)]
pub enum SlotAction {
    Select(Tool),
    Run(Cmd),
}

const fn on(label: &'static str, icon: &'static str, tool: Tool) -> ToolSlot {
    ToolSlot { label, icon, action: SlotAction::Select(tool) }
}

const fn run(label: &'static str, icon: &'static str, cmd: Cmd) -> ToolSlot {
    ToolSlot { label, icon, action: SlotAction::Run(cmd) }
}

pub const TOOL_SECTIONS: &[(&str, &[ToolSlot])] = &[
    (
        "Select",
        &[
            on("Pointer (V)", "pointer", Tool::Pointer),
            on("Subselection (A)", "subselect", Tool::Subselect),
            on("Scale (Q): drag outside the box to rotate", "scale", Tool::Scale),
            on("Skew", "skew", Tool::Skew),
            on("Distort", "distort", Tool::Distort),
            on("Crop (C)", "crop", Tool::Crop),
        ],
    ),
    (
        "Bitmap",
        &[
            on("Marquee (M): drag inside the selection to move pixels", "marquee", Tool::Marquee),
            on("Lasso (L): drag inside the selection to move pixels", "lasso", Tool::Lasso),
            on("Magic Wand (W)", "wand", Tool::Wand),
            on("Brush (B)", "brush", Tool::Brush),
            on("Pencil (Y)", "pencil", Tool::Pencil),
            on("Eraser (E)", "eraser", Tool::Eraser),
            on("Blur (R)", "blur", Tool::Blur),
            on("Rubber Stamp (S): Alt+click sets the source", "stamp", Tool::Stamp),
        ],
    ),
    (
        "Vector",
        &[
            on("Line (N)", "line", Tool::Line),
            on("Pen (P): drag to pull out curve handles", "pen", Tool::Pen),
            on("Rectangle (R)", "rect", Tool::Rect),
            on("Ellipse (U)", "ellipse", Tool::Ellipse),
            on("Text (T)", "text", Tool::Text),
            on("Freeform (O)", "freeform", Tool::Freeform),
            on("Knife (Y)", "knife", Tool::Knife),
        ],
    ),
    (
        "Web",
        &[
            on("Hotspot (J)", "hotspot", Tool::Hotspot),
            on("Slice (K)", "slice", Tool::Slice),
            run("Hide Slices and Hotspots (2)", "hide", Cmd::ShowWeb(false)),
            run("Show Slices and Hotspots (2)", "show", Cmd::ShowWeb(true)),
        ],
    ),
];

pub const COLOR_TOOLS: &[ToolSlot] = &[on("Eyedropper (I)", "eyedropper", Tool::Eyedropper), on("Paint Bucket (G)", "bucket", Tool::Bucket)];

pub const SCREEN_MODES: &[ToolSlot] = &[
    run("Standard Screen", "screen-standard", Cmd::ScreenMode(ScreenMode::Standard)),
    run("Full Screen with Menus", "screen-menus", Cmd::ScreenMode(ScreenMode::FullWithMenus)),
    run("Full Screen (F4 brings the panels back)", "screen-full", Cmd::ScreenMode(ScreenMode::Full)),
];

pub const VIEW_TOOLS: &[ToolSlot] = &[on("Hand (H)", "hand", Tool::Hand), on("Zoom (Z)", "zoom", Tool::Zoom)];

pub const ZOOM_LEVELS: &[u32] = &[6, 12, 25, 50, 66, 100, 150, 200, 300, 400, 800, 1600, 3200, 6400];

#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    New,
    Open,
    Save,
    SaveAs,
    Import,
    Export,
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Clear,
    Duplicate,
    ZoomIn,
    ZoomOut,
    ZoomTo(u32),
    FitAll,
    Rulers,
    Grid,
    SelectAll,
    Deselect,
    Arrange(Arrange),
    Align(Align),
    FlipH,
    FlipV,
    Filter(Filter),
    ShowWeb(bool),
    AddLayer,
    AddPage,
    About,
    Panel(Panel),
    HidePanels,
    ConvertToSymbol,
    BreakApart,
    PathOp(PathOp),
    Group,
    Ungroup,
    Rotate { clockwise: bool },
    CanvasSize,
    ImageSize,
    FitCanvas,
    ScreenMode(ScreenMode),
    FirstState,
    PreviousState,
    NextState,
    LastState,
    PlayStates,
    Close,
    Revert,
    Print,
    ImagePreview,
    InsertWeb(WebKind),
    InsertBitmap,
    InsertState,
    PasteAsMask,
    PasteInside,
    PasteAttributes,
    Clone,
    FitSelection,
    ShowGuides,
    LockGuides,
    SnapGuides,
    ClearGuides,
    SnapGrid,
    SmartGuides,
    SelectSimilar,
    SelectInverse,
    TrimCanvas,
    LockSelection,
    UnlockAll,
    FlattenSelection,
    MergeDown,
    FlattenLayers,
    PathToMarquee,
    SnapToPixel,
    Rotate180,
    UseTool(Tool),
    GroupAsMask,
    RemoveMask,
    TextBold,
    TextItalic,
    TextUnderline,
    TextAlign(TextAlign),
    TextToPaths,
    RepeatFilter,
    Param(ParamAction),
    DistributeToStates,
    DistributeToLayers,
}

/// Commands that open the settings dialog before they run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamAction {
    Feather,
    Expand,
    Contract,
    Border,
    Smooth,
    NumericTransform,
    GaussianBlur,
    MotionBlur,
    AddNoise,
    UnsharpMask,
    HueSaturation,
    BrightnessContrast,
    NewDocument,
}

/// One setting of a dialog: label, unit, default, minimum and maximum.
pub type ParamSpec = (&'static str, &'static str, f32, f32, f32);

impl ParamAction {
    pub fn title(self) -> &'static str {
        match self {
            ParamAction::Feather => "Feather Selection",
            ParamAction::Expand => "Expand Marquee",
            ParamAction::Contract => "Contract Marquee",
            ParamAction::Border => "Border Marquee",
            ParamAction::Smooth => "Smooth Marquee",
            ParamAction::NumericTransform => "Numeric Transform",
            ParamAction::GaussianBlur => "Gaussian Blur",
            ParamAction::MotionBlur => "Motion Blur",
            ParamAction::AddNoise => "Add Noise",
            ParamAction::UnsharpMask => "Unsharp Mask",
            ParamAction::HueSaturation => "Hue/Saturation",
            ParamAction::BrightnessContrast => "Brightness/Contrast",
            ParamAction::NewDocument => "New Document",
        }
    }

    pub fn params(self) -> &'static [ParamSpec] {
        match self {
            ParamAction::Feather => &[("Radius:", "pixels", 4.0, 0.0, 250.0)],
            ParamAction::Expand => &[("Expand by:", "pixels", 4.0, 1.0, 250.0)],
            ParamAction::Contract => &[("Contract by:", "pixels", 4.0, 1.0, 250.0)],
            ParamAction::Border => &[("Width:", "pixels", 4.0, 1.0, 250.0)],
            ParamAction::Smooth => &[("Radius:", "pixels", 4.0, 1.0, 100.0)],
            ParamAction::NumericTransform => &[
                ("Width:", "%", 100.0, 1.0, 10000.0),
                ("Height:", "%", 100.0, 1.0, 10000.0),
                ("Rotate:", "degrees", 0.0, -360.0, 360.0),
            ],
            ParamAction::GaussianBlur => &[("Radius:", "pixels", 3.0, 0.1, 250.0)],
            ParamAction::MotionBlur => &[("Angle:", "degrees", 0.0, -360.0, 360.0), ("Distance:", "pixels", 10.0, 1.0, 500.0)],
            ParamAction::AddNoise => &[("Amount:", "%", 20.0, 1.0, 400.0)],
            ParamAction::UnsharpMask => &[
                ("Amount:", "%", 50.0, 1.0, 500.0),
                ("Radius:", "pixels", 2.0, 0.1, 250.0),
                ("Threshold:", "levels", 0.0, 0.0, 255.0),
            ],
            ParamAction::HueSaturation => &[
                ("Hue:", "", 0.0, -180.0, 180.0),
                ("Saturation:", "", 0.0, -100.0, 100.0),
                ("Lightness:", "", 0.0, -100.0, 100.0),
            ],
            ParamAction::BrightnessContrast => &[("Brightness:", "", 0.0, -100.0, 100.0), ("Contrast:", "", 0.0, -100.0, 100.0)],
            ParamAction::NewDocument => &[("Width:", "pixels", 660.0, 1.0, 16000.0), ("Height:", "pixels", 500.0, 1.0, 16000.0)],
        }
    }

    /// The filter these settings describe, for the filter dialogs.
    pub fn filter(self, v: [f32; 3]) -> Option<Filter> {
        Some(match self {
            ParamAction::GaussianBlur => Filter::GaussianBlur { radius: v[0] },
            ParamAction::MotionBlur => Filter::MotionBlur { angle: v[0], distance: v[1] },
            ParamAction::AddNoise => Filter::AddNoise { amount: v[0] },
            ParamAction::UnsharpMask => Filter::UnsharpMask { amount: v[0], radius: v[1], threshold: v[2] },
            ParamAction::HueSaturation => Filter::HueSaturation { hue: v[0], saturation: v[1], lightness: v[2] },
            ParamAction::BrightnessContrast => Filter::BrightnessContrast { brightness: v[0], contrast: v[1] },
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenMode {
    Standard,
    FullWithMenus,
    Full,
}

/// Every window listed in the Window menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Toolbar,
    Tools,
    Properties,
    Optimize,
    History,
    Align,
    Pages,
    States,
    Layers,
    Styles,
    Path,
    ColorPalette,
    Swatches,
    AutoShapeProperties,
    AutoShapes,
    DocumentLibrary,
    CommonLibrary,
    Mixer,
    Info,
    Url,
    Find,
    SpecialCharacters,
    ImageEditing,
}

impl Panel {
    pub fn title(self) -> &'static str {
        match self {
            Panel::Toolbar => "Main Toolbar",
            Panel::Tools => "Tools",
            Panel::Properties => "Properties",
            Panel::Optimize => "Optimize",
            Panel::History => "History",
            Panel::Align => "Align",
            Panel::Pages => "Pages",
            Panel::States => "States",
            Panel::Layers => "Layers",
            Panel::Styles => "Styles",
            Panel::Path => "Path",
            Panel::ColorPalette => "Color Palette",
            Panel::Swatches => "Swatches",
            Panel::AutoShapeProperties => "Auto Shape Properties",
            Panel::AutoShapes => "Auto Shapes",
            Panel::DocumentLibrary => "Document Library",
            Panel::CommonLibrary => "Common Library",
            Panel::Mixer => "Color Mixer",
            Panel::Info => "Info",
            Panel::Url => "URL",
            Panel::Find => "Find",
            Panel::SpecialCharacters => "Special Characters",
            Panel::ImageEditing => "Image Editing",
        }
    }
}

/// Tab groups of the right-hand dock, top to bottom.
pub const DOCK_GROUPS: [&[Panel]; 7] = [
    &[Panel::Optimize, Panel::History, Panel::Align],
    &[Panel::Pages, Panel::States, Panel::Layers],
    &[Panel::Styles, Panel::ColorPalette, Panel::Swatches],
    &[Panel::SpecialCharacters, Panel::ImageEditing, Panel::Path, Panel::AutoShapes],
    &[Panel::DocumentLibrary, Panel::CommonLibrary],
    &[Panel::Mixer, Panel::Info, Panel::Url],
    &[Panel::AutoShapeProperties, Panel::Find],
];

/// Window-menu shortcuts. These work even while a field is being edited.
pub fn panel_shortcut(key: &str, control: bool, shift: bool, alt: bool) -> Option<Cmd> {
    let panel = match (key, control, shift, alt) {
        ("f4", false, false, false) => return Some(Cmd::HidePanels),
        ("f8", false, false, false) => return Some(Cmd::ConvertToSymbol),
        ("f2", true, false, false) => Panel::Tools,
        ("f3", true, false, false) => Panel::Properties,
        ("f6", false, false, false) => Panel::Optimize,
        ("f2", false, false, false) => Panel::Layers,
        ("f5", false, false, false) => Panel::Pages,
        ("f2", false, true, false) => Panel::States,
        ("f10", false, true, false) => Panel::History,
        ("f11", true, false, false) => Panel::Styles,
        ("f11", false, false, false) => Panel::DocumentLibrary,
        ("f7", false, false, false) => Panel::CommonLibrary,
        ("f10", false, true, true) => Panel::Url,
        ("f9", false, true, false) => Panel::Mixer,
        ("f9", true, false, false) => Panel::Swatches,
        ("f12", false, true, true) => Panel::Info,
        _ => return None,
    };
    Some(Cmd::Panel(panel))
}

pub enum Entry {
    Item(&'static str, &'static str, Option<Cmd>),
    Sep,
    Sub(&'static str, &'static [Entry]),
}

use Entry::{Item, Sep, Sub};

const fn cmd(label: &'static str, keys: &'static str, c: Cmd) -> Entry {
    Item(label, keys, Some(c))
}


pub const MENUS: &[(&str, &[Entry])] = &[
    (
        "File",
        &[
            cmd("New...", "Ctrl+N", Cmd::New),
            cmd("Open...", "Ctrl+O", Cmd::Open),
            cmd("Close", "Ctrl+W", Cmd::Close),
            Sep,
            cmd("Save", "Ctrl+S", Cmd::Save),
            cmd("Save As...", "Ctrl+Shift+S", Cmd::SaveAs),
            cmd("Revert", "", Cmd::Revert),
            Sep,
            cmd("Import...", "Ctrl+R", Cmd::Import),
            cmd("Export...", "Ctrl+Shift+R", Cmd::Export),
            cmd("Image Preview...", "", Cmd::ImagePreview),
            Sep,
            cmd("Print...", "Ctrl+P", Cmd::Print),
            Sep,
            cmd("Exit", "Alt+F4", Cmd::Exit),
        ],
    ),
    (
        "Edit",
        &[
            cmd("Undo", "Ctrl+Z", Cmd::Undo),
            cmd("Redo", "Ctrl+Y", Cmd::Redo),
            Sep,
            Sub(
                "Insert",
                &[
                    cmd("New Symbol...", "F8", Cmd::ConvertToSymbol),
                    Sep,
                    cmd("Hotspot", "Ctrl+Shift+H", Cmd::InsertWeb(WebKind::Hotspot)),
                    cmd("Rectangular Slice", "Alt+Shift+U", Cmd::InsertWeb(WebKind::Slice)),
                    Sep,
                    cmd("Empty Bitmap", "", Cmd::InsertBitmap),
                    Sep,
                    cmd("Layer", "", Cmd::AddLayer),
                    cmd("State", "", Cmd::InsertState),
                    cmd("Page", "", Cmd::AddPage),
                ],
            ),
            cmd("Find and Replace...", "Ctrl+F", Cmd::Panel(Panel::Find)),
            Sep,
            cmd("Cut", "Ctrl+X", Cmd::Cut),
            cmd("Copy", "Ctrl+C", Cmd::Copy),
            cmd("Paste", "Ctrl+V", Cmd::Paste),
            cmd("Clear", "Delete", Cmd::Clear),
            Sep,
            cmd("Paste as Mask", "", Cmd::PasteAsMask),
            cmd("Paste Inside", "Ctrl+Shift+V", Cmd::PasteInside),
            cmd("Paste Attributes", "Ctrl+Alt+Shift+V", Cmd::PasteAttributes),
            Sep,
            cmd("Duplicate", "Ctrl+Alt+D", Cmd::Duplicate),
            cmd("Clone", "Ctrl+Shift+D", Cmd::Clone),
        ],
    ),
    (
        "View",
        &[
            cmd("Zoom In", "Ctrl+=", Cmd::ZoomIn),
            cmd("Zoom Out", "Ctrl+-", Cmd::ZoomOut),
            Sub(
                "Magnification",
                &[
                    cmd("6%", "", Cmd::ZoomTo(6)),
                    cmd("12%", "", Cmd::ZoomTo(12)),
                    cmd("25%", "", Cmd::ZoomTo(25)),
                    cmd("50%", "", Cmd::ZoomTo(50)),
                    cmd("66%", "", Cmd::ZoomTo(66)),
                    cmd("100%", "Ctrl+1", Cmd::ZoomTo(100)),
                    cmd("150%", "", Cmd::ZoomTo(150)),
                    cmd("200%", "", Cmd::ZoomTo(200)),
                    cmd("300%", "", Cmd::ZoomTo(300)),
                    cmd("400%", "", Cmd::ZoomTo(400)),
                    cmd("800%", "", Cmd::ZoomTo(800)),
                    cmd("1600%", "", Cmd::ZoomTo(1600)),
                    cmd("3200%", "", Cmd::ZoomTo(3200)),
                    cmd("6400%", "", Cmd::ZoomTo(6400)),
                ],
            ),
            Sep,
            cmd("Fit Selection", "Ctrl+Alt+0", Cmd::FitSelection),
            cmd("Fit All", "Ctrl+0", Cmd::FitAll),
            Sep,
            cmd("Rulers", "Ctrl+Alt+R", Cmd::Rulers),
            Sub(
                "Grid",
                &[cmd("Show Grid", "Ctrl+Alt+G", Cmd::Grid), cmd("Snap to Grid", "Ctrl+Alt+Shift+G", Cmd::SnapGrid)],
            ),
            Sub(
                "Guides",
                &[
                    cmd("Show Guides", "Ctrl+;", Cmd::ShowGuides),
                    cmd("Lock Guides", "Ctrl+Alt+;", Cmd::LockGuides),
                    cmd("Snap to Guides", "Ctrl+Shift+;", Cmd::SnapGuides),
                    Sep,
                    cmd("Clear Guides", "", Cmd::ClearGuides),
                ],
            ),
            cmd("Smart Guides", "", Cmd::SmartGuides),
            Sep,
            cmd("Slice Guides", "", Cmd::ShowWeb(true)),
        ],
    ),
    (
        "Select",
        &[
            cmd("Select All", "Ctrl+A", Cmd::SelectAll),
            cmd("Deselect", "Ctrl+D", Cmd::Deselect),
            Sep,
            cmd("Select Similar", "", Cmd::SelectSimilar),
            cmd("Select Inverse", "Ctrl+Shift+I", Cmd::SelectInverse),
            cmd("Feather...", "", Cmd::Param(ParamAction::Feather)),
            Sep,
            cmd("Expand Marquee...", "", Cmd::Param(ParamAction::Expand)),
            cmd("Contract Marquee...", "", Cmd::Param(ParamAction::Contract)),
            cmd("Border Marquee...", "", Cmd::Param(ParamAction::Border)),
            cmd("Smooth Marquee...", "", Cmd::Param(ParamAction::Smooth)),
        ],
    ),
    (
        "Modify",
        &[
            Sub(
                "Canvas",
                &[
                    cmd("Image Size...", "", Cmd::ImageSize),
                    cmd("Canvas Size...", "", Cmd::CanvasSize),
                    Sep,
                    cmd("Trim Canvas", "Ctrl+Alt+T", Cmd::TrimCanvas),
                    cmd("Fit Canvas", "Ctrl+Alt+F", Cmd::FitCanvas),
                ],
            ),
            Sub("Animation", &[cmd("Distribute to States", "", Cmd::DistributeToStates), cmd("Play", "", Cmd::PlayStates)]),
            Sub(
                "Symbol",
                &[cmd("Convert to Symbol", "F8", Cmd::ConvertToSymbol), cmd("Break Apart", "Ctrl+B", Cmd::BreakApart)],
            ),
            Sub(
                "Mask",
                &[
                    cmd("Paste as Mask", "", Cmd::PasteAsMask),
                    cmd("Paste Inside", "", Cmd::PasteInside),
                    cmd("Group as Mask", "", Cmd::GroupAsMask),
                    Sep,
                    cmd("Delete Mask", "", Cmd::RemoveMask),
                ],
            ),
            Sep,
            cmd("Lock Selection", "Ctrl+Alt+L", Cmd::LockSelection),
            cmd("Unlock All", "Ctrl+Alt+Shift+L", Cmd::UnlockAll),
            cmd("Flatten Selection", "Ctrl+Alt+Shift+Z", Cmd::FlattenSelection),
            cmd("Merge Down", "Ctrl+E", Cmd::MergeDown),
            cmd("Flatten Layers", "", Cmd::FlattenLayers),
            Sep,
            Sub(
                "Transform",
                &[
                    cmd("Free Transform", "Ctrl+T", Cmd::UseTool(Tool::Scale)),
                    cmd("Scale", "", Cmd::UseTool(Tool::Scale)),
                    cmd("Skew", "", Cmd::UseTool(Tool::Skew)),
                    cmd("Distort", "", Cmd::UseTool(Tool::Distort)),
                    cmd("Numeric Transform...", "Ctrl+Shift+T", Cmd::Param(ParamAction::NumericTransform)),
                    Sep,
                    cmd("Rotate 180", "", Cmd::Rotate180),
                    cmd("Rotate 90 CW", "Ctrl+Shift+9", Cmd::Rotate { clockwise: true }),
                    cmd("Rotate 90 CCW", "Ctrl+Shift+7", Cmd::Rotate { clockwise: false }),
                    Sep,
                    cmd("Flip Horizontal", "", Cmd::FlipH),
                    cmd("Flip Vertical", "", Cmd::FlipV),
                ],
            ),
            Sub(
                "Arrange",
                &[
                    cmd("Bring to Front", "Ctrl+Shift+Up", Cmd::Arrange(Arrange::Front)),
                    cmd("Bring Forward", "Ctrl+Up", Cmd::Arrange(Arrange::Forward)),
                    cmd("Send Backward", "Ctrl+Down", Cmd::Arrange(Arrange::Backward)),
                    cmd("Send to Back", "Ctrl+Shift+Down", Cmd::Arrange(Arrange::Back)),
                ],
            ),
            Sub(
                "Align",
                &[
                    cmd("Left", "", Cmd::Align(Align::Left)),
                    cmd("Center Vertical", "", Cmd::Align(Align::CenterX)),
                    cmd("Right", "", Cmd::Align(Align::Right)),
                    Sep,
                    cmd("Top", "", Cmd::Align(Align::Top)),
                    cmd("Center Horizontal", "", Cmd::Align(Align::CenterY)),
                    cmd("Bottom", "", Cmd::Align(Align::Bottom)),
                ],
            ),
            Sep,
            cmd("Convert Path to Marquee", "", Cmd::PathToMarquee),
            Sub(
                "Combine Paths",
                &[
                    cmd("Union", "", Cmd::PathOp(PathOp::Union)),
                    cmd("Intersect", "", Cmd::PathOp(PathOp::Intersect)),
                    cmd("Punch", "", Cmd::PathOp(PathOp::Punch)),
                    cmd("Crop", "", Cmd::PathOp(PathOp::Crop)),
                    cmd("Join", "", Cmd::PathOp(PathOp::Join)),
                    cmd("Split", "", Cmd::PathOp(PathOp::Split)),
                ],
            ),
            Sub(
                "Alter Path",
                &[
                    cmd("Simplify", "", Cmd::PathOp(PathOp::Simplify)),
                    cmd("Expand Stroke", "", Cmd::PathOp(PathOp::ExpandStroke)),
                    cmd("Inset", "", Cmd::PathOp(PathOp::Inset)),
                    cmd("Outset", "", Cmd::PathOp(PathOp::Outset)),
                ],
            ),
            cmd("Snap To Pixel", "Ctrl+K", Cmd::SnapToPixel),
            Sep,
            cmd("Group", "Ctrl+G", Cmd::Group),
            cmd("Ungroup", "Ctrl+Shift+G", Cmd::Ungroup),
        ],
    ),
    (
        "Text",
        &[
            Sub(
                "Style",
                &[
                    cmd("Bold", "Ctrl+Shift+B", Cmd::TextBold),
                    cmd("Italic", "", Cmd::TextItalic),
                    cmd("Underline", "Ctrl+Shift+U", Cmd::TextUnderline),
                ],
            ),
            Sub(
                "Align",
                &[
                    cmd("Left", "", Cmd::TextAlign(TextAlign::Left)),
                    cmd("Centered", "", Cmd::TextAlign(TextAlign::Center)),
                    cmd("Right", "", Cmd::TextAlign(TextAlign::Right)),
                ],
            ),
            Sep,
            cmd("Convert to Paths", "Ctrl+Shift+P", Cmd::TextToPaths),
        ],
    ),
    (
        "Commands",
        &[
            Sub(
                "Document",
                &[cmd("Distribute to Layers", "", Cmd::DistributeToLayers), cmd("Distribute to States", "", Cmd::DistributeToStates)],
            ),
            Sub("Selection", &[cmd("Lock Selection", "", Cmd::LockSelection), cmd("Unlock All", "", Cmd::UnlockAll)]),
        ],
    ),
    (
        "Filters",
        &[
            cmd("Repeat Filter", "Ctrl+Alt+Shift+X", Cmd::RepeatFilter),
            Sep,
            Sub(
                "Adjust Color",
                &[
                    cmd("Auto Levels", "", Cmd::Filter(Filter::AutoLevels)),
                    cmd("Brightness/Contrast...", "", Cmd::Param(ParamAction::BrightnessContrast)),
                    cmd("Hue/Saturation...", "", Cmd::Param(ParamAction::HueSaturation)),
                    Sep,
                    cmd("Brighten", "", Cmd::Filter(Filter::Brighten)),
                    cmd("Darken", "", Cmd::Filter(Filter::Darken)),
                    cmd("Grayscale", "", Cmd::Filter(Filter::Grayscale)),
                    cmd("Invert", "Ctrl+Alt+Shift+I", Cmd::Filter(Filter::Invert)),
                ],
            ),
            Sub(
                "Blur",
                &[
                    cmd("Blur", "", Cmd::Filter(Filter::Blur)),
                    cmd("Blur More", "", Cmd::Filter(Filter::BlurMore)),
                    cmd("Gaussian Blur...", "", Cmd::Param(ParamAction::GaussianBlur)),
                    cmd("Motion Blur...", "", Cmd::Param(ParamAction::MotionBlur)),
                ],
            ),
            Sub("Noise", &[cmd("Add Noise...", "", Cmd::Param(ParamAction::AddNoise))]),
            Sub("Other", &[cmd("Convert to Alpha", "", Cmd::Filter(Filter::ConvertToAlpha)), cmd("Find Edges", "", Cmd::Filter(Filter::FindEdges))]),
            Sub(
                "Sharpen",
                &[
                    cmd("Sharpen", "", Cmd::Filter(Filter::Sharpen)),
                    cmd("Sharpen More", "", Cmd::Filter(Filter::SharpenMore)),
                    cmd("Unsharp Mask...", "", Cmd::Param(ParamAction::UnsharpMask)),
                ],
            ),
        ],
    ),
    (
        "Window",
        &[
            cmd("Hide Panels", "F4", Cmd::HidePanels),
            Sep,
            cmd("Main Toolbar", "", Cmd::Panel(Panel::Toolbar)),
            cmd("Tools", "Ctrl+F2", Cmd::Panel(Panel::Tools)),
            cmd("Properties", "Ctrl+F3", Cmd::Panel(Panel::Properties)),
            Sep,
            cmd("Optimize", "F6", Cmd::Panel(Panel::Optimize)),
            cmd("Layers", "F2", Cmd::Panel(Panel::Layers)),
            cmd("Pages", "F5", Cmd::Panel(Panel::Pages)),
            cmd("States", "Shift+F2", Cmd::Panel(Panel::States)),
            cmd("History", "Shift+F10", Cmd::Panel(Panel::History)),
            cmd("Auto Shapes", "", Cmd::Panel(Panel::AutoShapes)),
            cmd("Styles", "Ctrl+F11", Cmd::Panel(Panel::Styles)),
            cmd("Document Library", "F11", Cmd::Panel(Panel::DocumentLibrary)),
            cmd("Common Library", "F7", Cmd::Panel(Panel::CommonLibrary)),
            cmd("URL", "Alt+Shift+F10", Cmd::Panel(Panel::Url)),
            Sep,
            cmd("Color Mixer", "Shift+F9", Cmd::Panel(Panel::Mixer)),
            cmd("Swatches", "Ctrl+F9", Cmd::Panel(Panel::Swatches)),
            cmd("Color Palette", "", Cmd::Panel(Panel::ColorPalette)),
            cmd("Info", "Alt+Shift+F12", Cmd::Panel(Panel::Info)),
            cmd("Find", "Ctrl+F", Cmd::Panel(Panel::Find)),
            cmd("Align", "", Cmd::Panel(Panel::Align)),
            cmd("Auto Shape Properties", "", Cmd::Panel(Panel::AutoShapeProperties)),
            cmd("Path", "", Cmd::Panel(Panel::Path)),
            cmd("Special Characters", "", Cmd::Panel(Panel::SpecialCharacters)),
            cmd("Image Editing", "", Cmd::Panel(Panel::ImageEditing)),
        ],
    ),
    ("Help", &[cmd("About Emberframe", "", Cmd::About)]),
];
