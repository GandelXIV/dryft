/*
* Copyright (C) 2025 Filip Chovanec
*
* This program is free software: you can redistribute it and/or modify
* it under the terms of the GNU General Public License as published by
* the Free Software Foundation, either version 3 of the License, or
* (at your option) any later version.
*
* This program is distributed in the hope that it will be useful,
* but WITHOUT ANY WARRANTY; without even the implied warranty of
* MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
* GNU General Public License for more details.
*
* You should have received a copy of the GNU General Public License
* along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

use crate::frontend::IR;
use std::str::FromStr;

mod c11;

pub enum BackendCode {
    c11,
}

impl BackendCode {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "c11" => Some(Self::c11),
            _ => None,
        }
    }
}

pub fn back_pass(ir: &IR, backend: BackendCode) -> String {
    match backend {
        BackendCode::c11 => c11::codegen(ir),
    }
}
