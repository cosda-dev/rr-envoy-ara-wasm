// [CANON] Verified by Sodina - Era 5.
//
// RACE IO compatibility bridge:
// - This module intentionally stays thin.
// - Canonical RAC execution is owned by `ha:/e/hace/io/rac`.
// - Macro engine (`hace/me/race`) should orchestrate and delegate, not duplicate IO engine logic.

pub const RACE_IO_CANONICAL: &str = "ha:/e/hace/io/rac";

#[inline]
pub const fn canonical_io_path() -> &'static str {
    RACE_IO_CANONICAL
}
