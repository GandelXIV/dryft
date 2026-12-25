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

use crate::frontend::Action;
use crate::frontend::IR;

pub fn codegen(ir: &IR) -> String {
    let mut body = String::new();

    body.push_str(&format!(
        "\n#define STACK_SIZE {}\n",
        ir.config.maxdatadepth
    ));

    // places prototypes above rest to avoid calls to yet undefined functions
    for (fname, _) in ir.functions.iter() {
        body.push_str(&format!("void df_{}();\n", &fname));
    }

    body.push_str(include_str!("c11.c"));

    for ext in ir.external_functions.iter() {
        body.push_str(&format!("void {}();\n", ext));
    }

    for (name, func) in ir.functions.iter() {
        body.push_str(&format!("void df_{}() {{", &name));
        for act in func.body.iter() {
            let code: String = match act {
                // parse first so "09" becomes 9 (C reads a leading 0 as octal)
                Action::ConstInt(n) => {
                    format!("dryft_push((int64_t)({}));", n.parse::<i64>().unwrap())
                }

                Action::ConstBool(b) => format!("dryft_push({});", b),
                
                Action::ConstStr(s) => format!("dryft_push((int64_t)(intptr_t) \"{}\");", s),
                
                Action::Call(name) => format!("df_{}();", name),
                
                Action::CallExternal(name) => format!("{}();", name),
                
                Action::Add => "add();".to_string(),
                
                Action::Sub => "sub();".to_string(),
                
                Action::Mul => "mul();".to_string(),
                
                Action::Div => "div();".to_string(),
                
                Action::Equal => "simple_equality();".to_string(),
                
                Action::MoreThan => "num_greater();".to_string(),
                
                Action::MoreEqualThan => "num_greater_or_equal();".to_string(),
                
                Action::LessThan => "num_less_than();".to_string(),
                
                Action::LessEqualThan => "num_less_than_or_equal();".to_string(),
                
                Action::Not => "logical_not();".to_string(),
                
                Action::Both => "logical_and();".to_string(),
                
                Action::Swap => "swap();".to_string(),

                Action::Copy => "copy();".to_string(),

                Action::Drop => "drop();".to_string(),
                
                Action::LoopStart => "while (1) { ".to_string(),
                
                Action::Exit => "break;".to_string(),

                Action::ThenStart => "if (dryft_pop()) { ".to_string(),

                Action::LoopEnd | Action::ThenEnd => " }".to_string(),

            };
            body.push_str(&code);
        }
        body.push('}');
        body.push('\n');
    }

    body
}
