//! # Project::Support::Text::Kind_Block: Renders the shared `RouteRowKind` / `RouteRow` / `CreateRouteRow`

/// Renders the shared `RouteRowKind` / `RouteRow` / `CreateRouteRow`
/// Container-row block.
pub(in crate::Domain::Route::Project) fn Fn() -> &'static str {
	"export interface RouteRowKind extends Kind {\n\treadonly Body: RouteRowBody;\n\treadonly Name: \"RouteRow\";\n\treadonly Facets: NoFacets;\n}\n\nexport type RouteRow = Container<RouteRowKind>;\n\nexport const CreateRouteRow = (NoticeID: NoticeID, Body: RouteRowBody, Slots: ContainerSlots<RouteRowKind> = {}): RouteRow => CreateContainer<RouteRowKind>(NoticeID, Body, Slots);\n\n"
}
