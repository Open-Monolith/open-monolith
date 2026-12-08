pub(crate) mod viewport;
pub(crate) mod properties;
pub(crate) mod explorer;

use crate::icons::Icon;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum PaneKind {
    Viewport,
    Explorer,
    Properties,
    Assets,
    Console
}

impl PaneKind {
    pub const ALL: [Self; 5] = [
        Self::Viewport,
        Self::Explorer,
        Self::Properties,
        Self::Assets,
        Self::Console
    ];

    pub fn presentation(self) -> (&'static str, Icon) {
        match self {
        Self::Viewport      => ("Viewport", Icon::Viewport),
        Self::Explorer      => ("Explorer", Icon::Explorer),
        Self::Properties    => ("Properties", Icon::Properties),
        Self::Assets        => ("Assets", Icon::Assets),
        Self::Console       => ("Console", Icon::Console)
        }
    }
}