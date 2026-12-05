use std::collections::VecDeque;

use aoc;
use itertools::Itertools;

const EXPECTED: usize = 35332647;

aoc::solution!(EXPECTED, solve);

type Num = u32;
enum Button {
    Value(Num),
    Div(Num),
    Mul(Num),
    Replace((Num, Num)),
    Oct,
    Bksp,
}
fn set_digit(n: Num, pos: Num, d: Num) -> Num {
    let p = 10u32.pow(pos);
    n - (n / p % 10) * p + d * p
}

fn replace_digit(mut n: Num, a: Num, b: Num) -> Num {
    if n == 0 {
        return if a == 0 { b } else { 0 };
    }
    let (mut out, mut p) = (0, 1);
    while n > 0 {
        let d = n % 10;
        out += if d == a { b } else { d } * p;
        n /= 10;
        p *= 10;
    }
    out
}
fn oct(mut n: Num) -> Num {
    let (mut out, mut p) = (0, 1);
    while n > 0 {
        out += (n & 7) as Num * p;
        n >>= 3;
        p *= 10;
    }
    out
}
fn eval(button: &Button, number: Num) -> Num {
    return match button {
        Button::Value(x) => number * 10 + x,
        Button::Div(x) => number / x,
        Button::Mul(x) => number * x,
        Button::Bksp => number / 10,
        Button::Replace((x, y)) => replace_digit(number, *x, *y),
        Button::Oct => oct(number),
    };
}

fn solver(buttons: &Vec<Button>, visited: &mut [bool; 10000], queue: &mut VecDeque<Num>) {
    while let Some(num) = queue.pop_back() {
        for button in buttons {
            let new = eval(button, num);
            if new > 9999 || visited[new as usize] {
                continue;
            }
            visited[new as usize] = true;
            queue.push_front(new);
        }
    }
}
fn solve(input: &str) -> usize {
    let get_u8 = |c: char| c as u8 - '0' as u8;
    let buttons = input
        .split_whitespace()
        .map(|l| {
            if l == "[oct]" {
                return Button::Oct;
            }
            if l == "[bksp]" {
                return Button::Bksp;
            }
            let instr: Vec<char> = l.chars().collect();
            if instr.len() == 3 {
                return Button::Value(get_u8(instr[1]) as Num);
            };
            if instr.len() == 6 {
                return Button::Replace((get_u8(instr[1]) as Num, get_u8(instr[4]) as Num));
            }
            if instr[1] == '*' {
                return Button::Mul(get_u8(instr[2]) as Num);
            }
            return Button::Div(get_u8(instr[2]) as Num);
        })
        .collect();
    let mut visited = [false; 10000];
    let mut queue = VecDeque::new();
    queue.push_front(0);
    visited[0] = true;
    solver(&buttons, &mut visited, &mut queue);
    visited
        .into_iter()
        .enumerate()
        .filter_map(|(i, b)| if b { Some(i) } else { None })
        .sum()
}
