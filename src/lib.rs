use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

slint::include_modules!();

#[derive(Default)]
struct Calculator {
    input: String,
    last_expression: String,
    just_evaluated: bool,
}

impl Calculator {
    fn shown_expression(&self) -> String {
        self.input.replace('*', "×").replace('/', "÷")
    }

    fn press(&mut self, key: &str) -> (String, String) {
        match key {
            "AC" => {
                self.input.clear();
                self.last_expression.clear();
                self.just_evaluated = false;
            }
            "⌫" => {
                self.input.pop();
                self.just_evaluated = false;
            }
            "±" => self.toggle_sign(),
            "%" => self.apply_percent(),
            "=" => {
                if !self.input.is_empty() {
                    let expression = self.shown_expression();
                    match evaluate(&self.input) {
                        Ok(value) if value.is_finite() => {
                            self.last_expression = format!("{} =", expression);
                            self.input = format_number(value);
                            self.just_evaluated = true;
                        }
                        Ok(_) => self.last_expression = "Результат не определён".into(),
                        Err(message) => self.last_expression = message,
                    }
                }
            }
            "+" | "-" | "*" | "/" => self.add_operator(key),
            "." => self.add_decimal(),
            digit if digit.len() == 1 && digit.chars().all(|c| c.is_ascii_digit()) => {
                if self.just_evaluated {
                    self.input.clear();
                    self.last_expression.clear();
                    self.just_evaluated = false;
                }
                if self.input.ends_with(')') {
                    self.input.push('*');
                }
                self.input.push_str(digit);
            }
            _ => {}
        }

        let display = if self.input.is_empty() { "0".to_string() } else { self.input.clone() };
        let expression = if self.last_expression.is_empty() { self.shown_expression() } else { self.last_expression.clone() };
        (display.replace('*', "×").replace('/', "÷"), expression)
    }

    fn add_operator(&mut self, op: &str) {
        if self.input.is_empty() {
            if op == "-" { self.input.push('-'); }
            return;
        }
        if self.input.ends_with('.') { self.input.pop(); }
        if self.input.chars().last().is_some_and(|c| "+-*/".contains(c)) {
            self.input.pop();
        }
        self.input.push_str(op);
        self.just_evaluated = false;
        self.last_expression.clear();
    }

    fn add_decimal(&mut self) {
        if self.just_evaluated {
            self.input.clear();
            self.just_evaluated = false;
        }
        let current = self.input.rsplit(|c: char| "+-*/()".contains(c)).next().unwrap_or("");
        if !current.contains('.') {
            if current.is_empty() || current == "-" { self.input.push('0'); }
            self.input.push('.');
        }
        self.last_expression.clear();
    }

    fn toggle_sign(&mut self) {
        if self.input.is_empty() { self.input.push('-'); return; }
        let split = self.input.rfind(|c: char| "+-*/".contains(c));
        let start = match split {
            Some(i) if self.input.as_bytes()[i] == b'-' && (i == 0 || "+-*/".contains(self.input.as_bytes()[i - 1] as char)) => i,
            Some(i) => i + 1,
            None => 0,
        };
        if start < self.input.len() && self.input.as_bytes()[start] == b'-' {
            self.input.remove(start);
        } else {
            self.input.insert(start, '-');
        }
        self.just_evaluated = false;
        self.last_expression.clear();
    }

    fn apply_percent(&mut self) {
        if self.input.is_empty() { return; }
        let start = self.input.rfind(|c: char| "+-*/".contains(c)).map(|i| i + 1).unwrap_or(0);
        let tail = &self.input[start..];
        if let Ok(value) = tail.parse::<f64>() {
            self.input.replace_range(start.., &format_number(value / 100.0));
            self.just_evaluated = false;
            self.last_expression.clear();
        }
    }
}

fn format_number(value: f64) -> String {
    if value == 0.0 { return "0".into(); }
    if value.fract().abs() < 1e-10 && value.abs() < 1e15 {
        return format!("{:.0}", value);
    }
    let mut s = format!("{:.10}", value);
    while s.contains('.') && s.ends_with('0') { s.pop(); }
    if s.ends_with('.') { s.pop(); }
    s
}

// Recursive-descent parser: +, -, *, /, unary signs, parentheses and postfix %.
struct Parser { chars: Vec<char>, pos: usize }
impl Parser {
    fn new(input: &str) -> Self { Self { chars: input.chars().collect(), pos: 0 } }
    fn peek(&self) -> Option<char> { self.chars.get(self.pos).copied() }
    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) { self.pos += 1; true } else { false }
    }
    fn expression(&mut self) -> Result<f64, String> {
        let mut value = self.term()?;
        loop {
            if self.eat('+') { value += self.term()?; }
            else if self.eat('-') { value -= self.term()?; }
            else { break; }
        }
        Ok(value)
    }
    fn term(&mut self) -> Result<f64, String> {
        let mut value = self.factor()?;
        loop {
            if self.eat('*') { value *= self.factor()?; }
            else if self.eat('/') {
                let rhs = self.factor()?;
                if rhs == 0.0 { return Err("На ноль делить нельзя".into()); }
                value /= rhs;
            } else { break; }
        }
        Ok(value)
    }
    fn factor(&mut self) -> Result<f64, String> {
        if self.eat('+') { return self.factor(); }
        if self.eat('-') { return Ok(-self.factor()?); }
        let mut value;
        if self.eat('(') {
            value = self.expression()?;
            if !self.eat(')') { return Err("Не закрыта скобка".into()); }
        } else {
            let start = self.pos;
            let mut dot = false;
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() { self.pos += 1; }
                else if c == '.' && !dot { dot = true; self.pos += 1; }
                else { break; }
            }
            if start == self.pos { return Err("Проверьте выражение".into()); }
            let number: String = self.chars[start..self.pos].iter().collect();
            value = number.parse::<f64>().map_err(|_| "Некорректное число".to_string())?;
        }
        while self.eat('%') { value /= 100.0; }
        Ok(value)
    }
}
fn evaluate(input: &str) -> Result<f64, String> {
    let mut parser = Parser::new(input);
    let result = parser.expression()?;
    if parser.pos != parser.chars.len() { return Err("Проверьте выражение".into()); }
    Ok(result)
}

pub fn run_calculator() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let state = Rc::new(RefCell::new(Calculator::default()));
    let weak = ui.as_weak();
    ui.on_key_pressed(move |key| {
        let (display, expression) = state.borrow_mut().press(key.as_str());
        if let Some(ui) = weak.upgrade() {
            ui.set_display(display.into());
            ui.set_expression(expression.into());
        }
    });
    ui.run()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn respects_precedence() { assert_eq!(evaluate("2+3*4").unwrap(), 14.0); }
    #[test] fn handles_parentheses() { assert_eq!(evaluate("(2+3)*4").unwrap(), 20.0); }
    #[test] fn handles_percent() { assert_eq!(evaluate("200+10%").unwrap(), 200.1); }
    #[test] fn rejects_division_by_zero() { assert!(evaluate("8/0").is_err()); }
}


// Android's NativeActivity entry point. The APK is built as a cdylib by cargo-apk2.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Не удалось запустить Android backend Slint");
    run_calculator().expect("Не удалось запустить ASTRA Calculator");
}
