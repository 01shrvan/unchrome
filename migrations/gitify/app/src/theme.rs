use gpui::{App, Global, Hsla, WindowAppearance, rgb, rgba};

use crate::settings::ThemeChoice;

pub const FONT: &str = "Segoe UI";

#[derive(Clone, Debug)]
pub struct Theme {
    pub background: Hsla,
    pub sidebar: Hsla,
    pub sidebar_icon: Hsla,
    pub sidebar_hover: Hsla,
    pub footer: Hsla,
    pub account: Hsla,
    pub repository: Hsla,
    pub hover: Hsla,
    pub pressed: Hsla,
    pub control: Hsla,
    pub track: Hsla,
    pub field: Hsla,
    pub knob: Hsla,
    pub counter: Hsla,
    pub counter_checked: Hsla,
    pub popup: Hsla,
    pub selection: Hsla,
    pub tooltip: Hsla,
    pub on_tooltip: Hsla,
    pub code: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub border_faint: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub checked: Hsla,
    pub on_checked: Hsla,
    pub active: Hsla,
    pub danger: Hsla,
    pub caution: Hsla,
    pub green: Hsla,
    pub red: Hsla,
    pub purple: Hsla,
    pub yellow: Hsla,
}

impl Global for Theme {}

impl Theme {
    pub fn dark() -> Theme {
        Theme {
            background: rgb(0x151b23).into(),
            sidebar: rgb(0x24292e).into(),
            sidebar_icon: rgb(0xffffff).into(),
            sidebar_hover: rgba(0x656c7633).into(),
            footer: rgba(0x656c7633).into(),
            account: rgb(0x2a313c).into(),
            repository: rgb(0x212830).into(),
            hover: rgb(0x262c36).into(),
            pressed: rgb(0x2a313c).into(),
            control: rgb(0x212830).into(),
            track: rgb(0x010409).into(),
            field: rgb(0x0d1117).into(),
            knob: rgb(0x262c36).into(),
            counter: rgba(0x656c7633).into(),
            counter_checked: rgb(0x656c76).into(),
            popup: rgb(0x212830).into(),
            selection: rgba(0x388bfd66).into(),
            tooltip: rgb(0x3d444d).into(),
            on_tooltip: rgb(0xffffff).into(),
            code: rgba(0x656c7633).into(),
            border: rgb(0x3d444d).into(),
            border_strong: rgb(0x656c76).into(),
            border_faint: rgba(0x656c761a).into(),
            text: rgb(0xf0f6fc).into(),
            muted: rgb(0x9198a1).into(),
            accent: rgb(0x4493f8).into(),
            checked: rgb(0x1f6feb).into(),
            on_checked: rgb(0xffffff).into(),
            active: rgb(0x238636).into(),
            danger: rgb(0xfa5e55).into(),
            caution: rgb(0xdb6d28).into(),
            green: rgb(0x3fb950).into(),
            red: rgb(0xf85149).into(),
            purple: rgb(0xab7df8).into(),
            yellow: rgb(0xd29922).into(),
        }
    }

    pub fn light() -> Theme {
        Theme {
            background: rgb(0xffffff).into(),
            sidebar: rgb(0x24292e).into(),
            sidebar_icon: rgb(0xffffff).into(),
            sidebar_hover: rgba(0x656c7633).into(),
            footer: rgba(0x818b981f).into(),
            account: rgb(0xe6eaef).into(),
            repository: rgb(0xeff2f5).into(),
            hover: rgb(0xeff2f5).into(),
            pressed: rgb(0xe6eaef).into(),
            control: rgb(0xf6f8fa).into(),
            track: rgb(0xe6eaef).into(),
            field: rgb(0xffffff).into(),
            knob: rgb(0xffffff).into(),
            counter: rgba(0x818b981f).into(),
            counter_checked: rgb(0xddf4ff).into(),
            popup: rgb(0xeff2f5).into(),
            selection: rgba(0x0969da40).into(),
            tooltip: rgb(0x25292e).into(),
            on_tooltip: rgb(0xffffff).into(),
            code: rgba(0x818b981f).into(),
            border: rgb(0xd1d9e0).into(),
            border_strong: rgb(0x818b98).into(),
            border_faint: rgba(0x818b981a).into(),
            text: rgb(0x1f2328).into(),
            muted: rgb(0x59636e).into(),
            accent: rgb(0x0969da).into(),
            checked: rgb(0x0969da).into(),
            on_checked: rgb(0xffffff).into(),
            active: rgb(0x1f883d).into(),
            danger: rgb(0xd1242f).into(),
            caution: rgb(0xbc4c00).into(),
            green: rgb(0x1a7f37).into(),
            red: rgb(0xd1242f).into(),
            purple: rgb(0x8250df).into(),
            yellow: rgb(0x9a6700).into(),
        }
    }

    pub fn pick(choice: ThemeChoice, system: WindowAppearance) -> Theme {
        let system_is_dark = matches!(
            system,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        match choice {
            ThemeChoice::Dark => Theme::dark(),
            ThemeChoice::Light => Theme::light(),
            ThemeChoice::System if system_is_dark => Theme::dark(),
            ThemeChoice::System => Theme::light(),
        }
    }

    pub fn of(cx: &App) -> Theme {
        cx.global::<Theme>().clone()
    }
}
