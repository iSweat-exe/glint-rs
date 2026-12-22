// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Reading a SQLite database with the SQLite that comes with Windows
//! (`winsqlite3.dll`): the few calls needed, nothing to compile or ship.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;
use std::ptr::null_mut;

// Without ".dll": Rust adds it.
#[link(name = "winsqlite3", kind = "raw-dylib")]
unsafe extern "system" {
    fn sqlite3_open_v2(
        name: *const c_char,
        db: *mut *mut c_void,
        flags: c_int,
        vfs: *const c_char,
    ) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_prepare_v2(
        db: *mut c_void,
        sql: *const c_char,
        len: c_int,
        statement: *mut *mut c_void,
        tail: *mut *const c_char,
    ) -> c_int;
    fn sqlite3_step(statement: *mut c_void) -> c_int;
    fn sqlite3_finalize(statement: *mut c_void) -> c_int;
    fn sqlite3_column_count(statement: *mut c_void) -> c_int;
    fn sqlite3_column_type(statement: *mut c_void, column: c_int) -> c_int;
    fn sqlite3_column_int64(statement: *mut c_void, column: c_int) -> i64;
    fn sqlite3_column_blob(statement: *mut c_void, column: c_int) -> *const u8;
    fn sqlite3_column_bytes(statement: *mut c_void, column: c_int) -> c_int;
}

const OK: c_int = 0;
const ROW: c_int = 100;
const DONE: c_int = 101;
const READ_ONLY: c_int = 0x1;
const READ_WRITE: c_int = 0x2;
const CREATE: c_int = 0x4;
const URI: c_int = 0x40;
const INTEGER: c_int = 1;
const NULL: c_int = 5;

/// A value of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Null,
    Int(i64),
    /// A blob, or a text's bytes.
    Bytes(Vec<u8>),
}

pub struct Database(*mut c_void);

impl Drop for Database {
    fn drop(&mut self) {
        // SAFETY: opened by `open_with`, every statement is finalized.
        unsafe { sqlite3_close(self.0) };
    }
}

/// `path` as a `file:` URI.
fn uri(path: &Path) -> String {
    let mut out = String::from("file:///");
    for byte in path.to_string_lossy().replace('\\', "/").bytes() {
        if byte.is_ascii_alphanumeric() || b"/:._-".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

impl Database {
    fn open_with(name: &str, flags: c_int) -> Result<Self, String> {
        let name = CString::new(name).map_err(|_| "a path with a zero byte")?;
        let mut db = null_mut();
        // SAFETY: `name` ends with a zero; `db` receives the handle.
        let code = unsafe { sqlite3_open_v2(name.as_ptr(), &mut db, flags, std::ptr::null()) };
        // A failed open still gives a handle to close.
        let db = Self(db);
        if code == OK {
            Ok(db)
        } else {
            Err(format!("SQLite open: {code}"))
        }
    }

    /// Another program's database, which is not running: nothing is written,
    /// locked or created (`immutable`).
    pub fn open_immutable(path: &Path) -> Result<Self, String> {
        let name = format!("{}?immutable=1", uri(path));
        Self::open_with(&name, READ_ONLY | URI)
    }

    /// For tests: a new database to write into.
    pub fn create(path: &Path) -> Result<Self, String> {
        Self::open_with(&path.to_string_lossy(), READ_WRITE | CREATE)
    }

    /// Runs one statement; its rows.
    pub fn query(&self, sql: &CStr) -> Result<Vec<Vec<Value>>, String> {
        let mut statement = null_mut();
        // SAFETY: the database is open; `sql` ends with a zero.
        let code =
            unsafe { sqlite3_prepare_v2(self.0, sql.as_ptr(), -1, &mut statement, null_mut()) };
        if code != OK {
            return Err(format!("SQLite prepare: {code}"));
        }
        let mut rows = Vec::new();
        let done = loop {
            // SAFETY: prepared above, finalized below.
            match unsafe { sqlite3_step(statement) } {
                ROW => {
                    // SAFETY: on a row; the columns are those of the statement.
                    let row = unsafe {
                        (0..sqlite3_column_count(statement))
                            .map(|i| value(statement, i))
                            .collect()
                    };
                    rows.push(row);
                }
                code => break code,
            }
        };
        // SAFETY: not used after.
        unsafe { sqlite3_finalize(statement) };
        if done == DONE {
            Ok(rows)
        } else {
            Err(format!("SQLite step: {done}"))
        }
    }
}

/// SAFETY: `statement` is on a row and has the column `i`.
unsafe fn value(statement: *mut c_void, i: c_int) -> Value {
    // SAFETY: as the function's; the blob is copied before the next step.
    unsafe {
        match sqlite3_column_type(statement, i) {
            NULL => Value::Null,
            INTEGER => Value::Int(sqlite3_column_int64(statement, i)),
            _ => {
                let data = sqlite3_column_blob(statement, i);
                let len = sqlite3_column_bytes(statement, i).max(0) as usize;
                if data.is_null() || len == 0 {
                    Value::Bytes(Vec::new())
                } else {
                    Value::Bytes(std::slice::from_raw_parts(data, len).to_vec())
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_database_is_read() {
        let path = std::env::temp_dir().join(format!("glint sqlite #{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        {
            let db = Database::create(&path).unwrap();
            db.query(c"CREATE TABLE t(a INTEGER, b BLOB, c TEXT)")
                .unwrap();
            db.query(c"INSERT INTO t VALUES (7, X'00ff', NULL)")
                .unwrap();
        }
        let rows = Database::open_immutable(&path)
            .unwrap()
            .query(c"SELECT a, b, c FROM t")
            .unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            rows,
            [vec![Value::Int(7), Value::Bytes(vec![0, 255]), Value::Null]]
        );
    }
}
