//! Parser seguro para las fórmulas heredadas de la aplicación Django.
//! No ejecuta código: solo acepta números, variables, operadores y
//! condicionales de la sintaxis definida por la migración.

#[derive(Clone, Copy, Debug)]
pub struct FormulaContext {
    pub tipo: i64,
    pub revestimiento: i64,
    pub mosquito: bool,
    pub ancho: f64,
    pub alto: f64,
    pub ancho_hoja: f64,
    pub alto_lama: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    EqEq,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
}

fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut i = 0;
    let bytes = source.as_bytes();
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' {
            let start = i;
            i += 1;
            while i < bytes.len()
                && ((bytes[i] as char).is_ascii_digit() || bytes[i] as char == '.')
            {
                i += 1;
            }
            let value = source[start..i]
                .parse::<f64>()
                .map_err(|_| "número inválido".to_string())?;
            tokens.push(Token::Number(value));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            i += 1;
            while i < bytes.len()
                && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] as char == '_')
            {
                i += 1;
            }
            tokens.push(Token::Ident(source[start..i].to_string()));
            continue;
        }
        let token = match ch {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '[' => Token::LBracket,
            ']' => Token::RBracket,
            ',' => Token::Comma,
            '=' if bytes.get(i + 1) == Some(&b'=') => {
                i += 1;
                Token::EqEq
            }
            _ => return Err(format!("símbolo no permitido: '{ch}'")),
        };
        tokens.push(token);
        i += 1;
    }
    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    ctx: FormulaContext,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }
    fn take(&mut self) -> Option<Token> {
        let token = self.peek()?.clone();
        self.pos += 1;
        Some(token)
    }
    fn keyword(&self, word: &str) -> bool {
        matches!(self.peek(), Some(Token::Ident(value)) if value == word)
    }

    fn conditional(&mut self) -> Result<f64, String> {
        let yes = self.arithmetic()?;
        if !self.keyword("if") {
            return Ok(yes);
        }
        self.take();
        let condition = self.condition()?;
        if !self.keyword("else") {
            return Err("falta 'else' en la fórmula".into());
        }
        self.take();
        let no = self.conditional()?;
        Ok(if condition { yes } else { no })
    }

    fn condition(&mut self) -> Result<bool, String> {
        let mut result = self.condition_atom()?;
        while self.keyword("and") {
            self.take();
            result = self.condition_atom()? && result;
        }
        Ok(result)
    }

    fn condition_atom(&mut self) -> Result<bool, String> {
        let left = self.variable()?;
        match self.take() {
            Some(Token::EqEq) => Ok((left - self.number()?).abs() < f64::EPSILON),
            Some(Token::Ident(op)) if op == "in" => {
                if self.take() != Some(Token::LBracket) {
                    return Err("se esperaba '[' después de in".into());
                }
                let mut found = false;
                loop {
                    let value = self.number()?;
                    found |= (left - value).abs() < f64::EPSILON;
                    match self.take() {
                        Some(Token::Comma) => continue,
                        Some(Token::RBracket) => break,
                        _ => return Err("lista de condición inválida".into()),
                    }
                }
                Ok(found)
            }
            _ => Err("condición inválida; use == o in [..]".into()),
        }
    }

    fn arithmetic(&mut self) -> Result<f64, String> {
        let mut value = self.term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.take();
                    value += self.term()?;
                }
                Some(Token::Minus) => {
                    self.take();
                    value -= self.term()?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn term(&mut self) -> Result<f64, String> {
        let mut value = self.factor()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.take();
                    value *= self.factor()?;
                }
                Some(Token::Slash) => {
                    self.take();
                    let divisor = self.factor()?;
                    if divisor == 0.0 {
                        return Err("división por cero".into());
                    }
                    value /= divisor;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn factor(&mut self) -> Result<f64, String> {
        match self.take() {
            Some(Token::Number(value)) => Ok(value),
            Some(Token::Minus) => Ok(-self.factor()?),
            Some(Token::LParen) => {
                let value = self.arithmetic()?;
                if self.take() != Some(Token::RParen) {
                    return Err("falta ')'".into());
                }
                Ok(value)
            }
            Some(Token::Ident(name)) => self.context_value(&name),
            _ => Err("expresión aritmética inválida".into()),
        }
    }

    fn variable(&mut self) -> Result<f64, String> {
        match self.take() {
            Some(Token::Ident(name)) => self.context_value(&name),
            _ => Err("se esperaba una variable".into()),
        }
    }

    fn number(&mut self) -> Result<f64, String> {
        match self.take() {
            Some(Token::Number(value)) => Ok(value),
            _ => Err("se esperaba un número".into()),
        }
    }

    fn context_value(&self, name: &str) -> Result<f64, String> {
        match name {
            "TIPO" => Ok(self.ctx.tipo as f64),
            "REVESTIMIENTO" => Ok(self.ctx.revestimiento as f64),
            "MOSQUITERO" => Ok(self.ctx.mosquito as i32 as f64),
            "ANCHO" => Ok(self.ctx.ancho),
            "ALTO" => Ok(self.ctx.alto),
            "ANCHO_HOJA" => Ok(self.ctx.ancho_hoja),
            "ALTO_LAMA" => Ok(self.ctx.alto_lama),
            _ => Err(format!("variable no permitida: {name}")),
        }
    }
}

pub fn evaluate(source: &str, ctx: FormulaContext) -> Result<f64, String> {
    let tokens = tokenize(source)?;
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        ctx,
    };
    let value = parser.conditional()?;
    if parser.peek().is_some() {
        return Err("la fórmula contiene una expresión no compatible".into());
    }
    if !value.is_finite() {
        return Err("la fórmula produjo un número inválido".into());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx(tipo: i64) -> FormulaContext {
        FormulaContext {
            tipo,
            revestimiento: 8,
            mosquito: true,
            ancho: 2.0,
            alto: 1.0,
            ancho_hoja: 1.5,
            alto_lama: 0.5,
        }
    }

    #[test]
    fn evaluates_arithmetic_and_membership() {
        assert_eq!(
            evaluate("ANCHO*2 + ALTO if TIPO in [6,7] else 0", ctx(6)).unwrap(),
            5.0
        );
    }
    #[test]
    fn evaluates_chained_conditions_and_and() {
        assert_eq!(
            evaluate(
                "ANCHO*ALTO if MOSQUITERO == 1 and TIPO in [2,3] else 0",
                ctx(2)
            )
            .unwrap(),
            2.0
        );
    }
    #[test]
    fn rejects_unknown_code() {
        assert!(evaluate("__import__('os')", ctx(1)).is_err());
    }
    #[test]
    fn rejects_malformed_formula() {
        assert!(evaluate("ANCHO if TIPO in [1]", ctx(1)).is_err());
    }
}
