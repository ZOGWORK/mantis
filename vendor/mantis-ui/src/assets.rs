use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct Assets;

macro_rules! svg_icon {
    ($body:expr) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
            $body,
            "</svg>"
        )
        .as_bytes()
    };
}

const ICONS: &[(&str, &[u8])] = &[
    (
        "icons/check.svg",
        svg_icon!(r#"<path d="M5 12l5 5l10 -10" />"#),
    ),
    (
        "icons/plus.svg",
        svg_icon!(r#"<path d="M12 5l0 14" /><path d="M5 12l14 0" />"#),
    ),
    (
        "icons/x.svg",
        svg_icon!(r#"<path d="M18 6l-12 12" /><path d="M6 6l12 12" />"#),
    ),
    (
        "icons/arrow-up.svg",
        svg_icon!(r#"<path d="M12 5l0 14" /><path d="M18 11l-6 -6" /><path d="M6 11l6 -6" />"#),
    ),
    (
        "icons/arrow-up-right.svg",
        svg_icon!(r#"<path d="M17 7l-10 10" /><path d="M8 7l9 0l0 9" />"#),
    ),
    (
        "icons/chevron-down.svg",
        svg_icon!(r#"<path d="M6 9l6 6l6 -6" />"#),
    ),
    (
        "icons/chevron-right.svg",
        svg_icon!(r#"<path d="M9 6l6 6l-6 6" />"#),
    ),
    (
        "icons/circle-check.svg",
        svg_icon!(r#"<circle cx="12" cy="12" r="9" /><path d="M9 12l2 2l4 -4" />"#),
    ),
    (
        "icons/alert-triangle.svg",
        svg_icon!(
            r#"<path d="M12 9v4" /><path d="M10.363 3.591l-8.106 13.534a1.914 1.914 0 0 0 1.636 2.871h16.214a1.914 1.914 0 0 0 1.636 -2.87l-8.106 -13.536a1.914 1.914 0 0 0 -3.274 0z" /><path d="M12 16h.01" />"#
        ),
    ),
    (
        "icons/alert-octagon.svg",
        svg_icon!(
            r#"<path d="M12.802 2.165l5.575 2.389c.48 .206 .863 .589 1.07 1.07l2.388 5.574c.22 .512 .22 1.092 0 1.604l-2.389 5.575c-.206 .48 -.589 .863 -1.07 1.07l-5.574 2.388c-.512 .22 -1.092 .22 -1.604 0l-5.575 -2.389a2.036 2.036 0 0 1 -1.07 -1.07l-2.388 -5.574a2.036 2.036 0 0 1 0 -1.604l2.389 -5.575c.206 -.48 .589 -.863 1.07 -1.07l5.574 -2.388a2.036 2.036 0 0 1 1.604 0z" /><path d="M12 8v4" /><path d="M12 16h.01" />"#
        ),
    ),
    (
        "icons/info-circle.svg",
        svg_icon!(
            r#"<circle cx="12" cy="12" r="9" /><path d="M12 9h.01" /><path d="M11 12h1v4h1" />"#
        ),
    ),
    (
        "icons/loader.svg",
        svg_icon!(
            r#"<path d="M12 6l0 -3" /><path d="M16.25 7.75l2.15 -2.15" /><path d="M18 12l3 0" /><path d="M16.25 16.25l2.15 2.15" /><path d="M12 18l0 3" /><path d="M7.75 16.25l-2.15 2.15" /><path d="M6 12l-3 0" /><path d="M7.75 7.75l-2.15 -2.15" />"#
        ),
    ),
    (
        "icons/inbox.svg",
        svg_icon!(
            r#"<rect x="4" y="4" width="16" height="16" rx="2" /><path d="M4 13h3l3 3h4l3 -3h3" />"#
        ),
    ),
    (
        "icons/package.svg",
        svg_icon!(
            r#"<path d="M12 3l8 4.5l0 9l-8 4.5l-8 -4.5l0 -9l8 -4.5" /><path d="M12 12l8 -4.5" /><path d="M12 12l0 9" /><path d="M12 12l-8 -4.5" />"#
        ),
    ),
    (
        "icons/pointer.svg",
        svg_icon!(
            r#"<path d="M7.904 17.563a1.2 1.2 0 0 0 2.228 .308l2.09 -3.093l4.907 4.907a1.067 1.067 0 0 0 1.509 0l1.047 -1.047a1.067 1.067 0 0 0 0 -1.509l-4.907 -4.907l3.113 -2.09a1.2 1.2 0 0 0 -.309 -2.228l-13.582 -3.904l3.904 13.563z" />"#
        ),
    ),
    (
        "icons/lock.svg",
        svg_icon!(
            r#"<rect x="5" y="11" width="14" height="10" rx="2" /><circle cx="12" cy="16" r="1" /><path d="M8 11v-4a4 4 0 0 1 8 0v4" />"#
        ),
    ),
    (
        "icons/search.svg",
        svg_icon!(r#"<circle cx="10" cy="10" r="7" /><path d="M21 21l-6 -6" />"#),
    ),
    (
        "icons/trash.svg",
        svg_icon!(
            r#"<path d="M4 7l16 0" /><path d="M10 11l0 6" /><path d="M14 11l0 6" /><path d="M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2 -2l1 -12" /><path d="M9 7v-3a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v3" />"#
        ),
    ),
    (
        "icons/copy.svg",
        svg_icon!(
            r#"<rect x="8" y="8" width="12" height="12" rx="2" /><path d="M16 8v-2a2 2 0 0 0 -2 -2h-8a2 2 0 0 0 -2 2v8a2 2 0 0 0 2 2h2" />"#
        ),
    ),
    (
        "icons/cpu.svg",
        svg_icon!(r#"<rect x="5" y="5" width="14" height="14" rx="1" /><path d="M9 9h6v6h-6z" />"#),
    ),
    (
        "icons/circuit-diode.svg",
        svg_icon!(
            r#"<path d="M2 12h6" /><path d="M16 12h6" /><path d="M8 7l8 5l-8 5z" /><path d="M16 7v10" />"#
        ),
    ),
    (
        "icons/arrow-back-up.svg",
        svg_icon!(r#"<path d="M9 14l-4 -4l4 -4" /><path d="M5 10h11a4 4 0 1 1 0 8h-1" />"#),
    ),
    (
        "icons/download.svg",
        svg_icon!(
            r#"<path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-2" /><path d="M7 11l5 5l5 -5" /><path d="M12 4l0 12" />"#
        ),
    ),
    (
        "icons/ruler-measure.svg",
        svg_icon!(
            r#"<path d="M19.875 12c.621 0 1.125 .512 1.125 1.143v5.714c0 .631 -.504 1.143 -1.125 1.143h-15.875a1 1 0 0 1 -1 -1v-5.857c0 -.631 .504 -1.143 1.125 -1.143h15.75z" /><path d="M9 12v2" /><path d="M6 12v3" /><path d="M12 12v3" /><path d="M18 12v3" /><path d="M15 12v2" /><path d="M3 3v4" /><path d="M3 5h18" /><path d="M21 3v4" />"#
        ),
    ),
    (
        "icons/chevron-left.svg",
        svg_icon!(r#"<path d="M15 6l-6 6l6 6" />"#),
    ),
    (
        "icons/chevron-up.svg",
        svg_icon!(r#"<path d="M6 15l6 -6l6 6" />"#),
    ),
];

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .map(|(p, _)| SharedString::from(*p))
            .collect())
    }
}
