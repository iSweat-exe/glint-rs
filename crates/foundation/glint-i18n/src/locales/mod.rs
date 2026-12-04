// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! One dictionary per language.

mod de;
mod en;
mod es;
mod fr;
mod it;
mod table;

pub(crate) use de::DE;
pub(crate) use en::EN;
pub(crate) use es::ES;
pub(crate) use fr::FR;
pub(crate) use it::IT;
pub(crate) use table::TABLE;
