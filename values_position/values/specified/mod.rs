pub use stylo_values_core::values::specified::*;
pub mod align;
pub mod column;
pub mod counters;
pub mod flex;
pub mod grid;
pub mod intersection_observer;
pub mod page;
pub mod table;
pub use self::align::{ContentDistribution, ItemPlacement, JustifyItems, SelfAlignment};
pub use self::column::{ColumnCount, ColumnFill, ColumnSpan};
pub use self::counters::{Content, ContentItem, CounterIncrement, CounterReset, CounterSet};
pub use self::flex::FlexBasis;
pub use self::page::{PageName, PageOrientation, PageSize, PageSizeOrientation, PaperSize};
pub use self::table::{BorderCollapse, EmptyCells, TableLayout};

pub use super::generics::grid::GridTemplateComponent as GenericGridTemplateComponent;
use super::generics::grid::{
    GridLine as GenericGridLine, ImplicitGridTracks as GenericImplicitGridTracks,
    TrackBreadth as GenericTrackBreadth, TrackList as GenericTrackList,
    TrackSize as GenericTrackSize,
};
pub type TrackBreadth = GenericTrackBreadth<LengthPercentage>;
pub type TrackSize = GenericTrackSize<LengthPercentage>;
pub type ImplicitGridTracks = GenericImplicitGridTracks<TrackSize>;
pub type TrackList = GenericTrackList<LengthPercentage, Integer>;
pub type GridLine = GenericGridLine<Integer>;
pub type GridTemplateComponent = GenericGridTemplateComponent<LengthPercentage, Integer>;
