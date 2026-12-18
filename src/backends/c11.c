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

#include <stdio.h>
#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

#define STACK_SIZE 1000

int64_t stack [STACK_SIZE];
int64_t* sptr = stack;
int last_condition = false;

extern void dryft_push(int64_t x) {
  *sptr = x;
  sptr += 1;
  if (sptr >= stack + STACK_SIZE) {
    // PANIC handle
  }
}

extern int64_t dryft_pop() {
  if (sptr <= 0) {
    // PANIC
  }
  sptr -= 1;
  return *sptr;
}

inline static int64_t top() {
  return *sptr;
}

/* define methods */

inline static void add() {
  dryft_push(dryft_pop() + dryft_pop());
}

inline static void mul() {
  dryft_push(dryft_pop() * dryft_pop());
}

inline static void sub() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a - b);
}

inline static void div() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a / b);
}

inline static void mod() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a % b);
}

inline static void copy() {
  int64_t a = dryft_pop();
  dryft_push(a);
  dryft_push(a);
}

inline static void drop() {
  dryft_pop();
}

inline static void swap() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(b);
  dryft_push(a);
}

inline static void simple_equality() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a == b);
}

inline static void simple_non_equality() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a != b);
}

inline static void logical_not() {
  int64_t a = dryft_pop();
  dryft_push(! a);
}

inline static void logical_and() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a && b);
}

inline static void logical_or() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a || b);
}

inline static void num_greater() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a > b);
}

inline static void num_greater_or_equal() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a >= b);
}

inline static void num_less_than() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a < b);
}

inline static void num_less_than_or_equal() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a <= b);
}

inline static void bw_xor() {
  int64_t b = dryft_pop();
  int64_t a = dryft_pop();
  dryft_push(a ^ b);
}

void dryft_main() {
  df_main();
}
