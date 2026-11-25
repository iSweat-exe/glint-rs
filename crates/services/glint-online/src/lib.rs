// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Services on the internet: weather, calendars, accounts, AI usage.

#![cfg(windows)]
#![forbid(unsafe_code)]

pub mod accounts;
pub mod ai_usage;
pub mod calendar;
pub mod osu;
mod pictures;
pub mod posthog;
pub mod social;
pub mod steam;
pub mod weather;
