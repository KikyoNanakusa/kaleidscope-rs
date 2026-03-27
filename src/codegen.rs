use crate::{
    ast::{BinaryExpr, CallExpr, Expr, Function, Program, Prototype, TopLevelExpr},
    token::OperatorKind,
};

#[derive(Debug, PartialEq)]
pub struct CodeGenError(pub String);

enum Operand {
    Value(f64), // TODO: Add more types
    Register(String),
}

pub struct ModuleGen {
    lines: Vec<String>,
    counter: usize,
    anon_expr_counter: usize,
}

impl ModuleGen {
    pub fn new() -> Self {
        ModuleGen {
            lines: vec![],
            counter: 0,
            anon_expr_counter: 0,
        }
    }

    fn next_counter(&mut self) -> usize {
        let counter = self.counter;
        self.counter += 1;
        counter
    }

    fn reset_counter(&mut self) {
        self.counter = 0;
    }

    fn next_anon_expr_counter(&mut self) -> usize {
        let counter = self.anon_expr_counter;
        self.anon_expr_counter += 1;
        counter
    }

    pub fn generate(&mut self, program: &Program) -> Result<String, CodeGenError> {
        for top_level_expr in program.top_level_exprs.iter() {
            self.generate_top_level_expr(top_level_expr)?;
        }
        Ok(self.lines.join("\n"))
    }

    fn generate_top_level_expr(
        &mut self,
        top_level_expr: &TopLevelExpr,
    ) -> Result<(), CodeGenError> {
        match top_level_expr {
            TopLevelExpr::Definition(function) => self.generate_definition(function),
            TopLevelExpr::External(external) => self.generate_external(external),
            TopLevelExpr::Expr(expr) => {
                let function = Function {
                    prototype: Prototype {
                        name: format!("anon_expr_{}", self.next_anon_expr_counter()),
                        args: vec![],
                    },
                    body: expr.clone(),
                };
                self.generate_definition(&function)
            }
            TopLevelExpr::Semicolon => Ok(()),
            TopLevelExpr::Eof => Ok(()),
        }
    }

    fn generate_external(&mut self, external: &Prototype) -> Result<(), CodeGenError> {
        let args = external
            .args
            .iter()
            .map(|_| "double".to_string())
            .collect::<Vec<String>>()
            .join(", ");
        self.lines
            .push(format!("declare double @{} ({})", external.name, args));
        Ok(())
    }

    /// Generates a function definition.
    /// ref: https://llvm.org/docs/LangRef.html#functions
    fn generate_definition(&mut self, function: &Function) -> Result<(), CodeGenError> {
        self.reset_counter();
        let args = function
            .prototype
            .args
            .iter()
            .map(|arg| format!("double %{}", arg))
            .collect::<Vec<String>>()
            .join(", ");

        self.lines.push(format!(
            "define double @{}({}) {{",
            function.prototype.name, args
        ));
        let result = self.generate_expr(&function.body)?;
        self.lines
            .push(format!("ret double {}", self.operand_to_string(&result)));
        self.lines.push("}".to_string());

        Ok(())
    }

    fn generate_expr(&mut self, expr: &Expr) -> Result<Operand, CodeGenError> {
        match expr {
            Expr::Number(number) => Ok(Operand::Value(*number)),
            Expr::Variable(variable) => Ok(Operand::Register(variable.clone())),
            Expr::Binary(binary_expr) => self.generate_binary_expr(binary_expr),
            Expr::Call(call_expr) => self.generate_call_expr(call_expr),
        }
    }

    fn generate_call_expr(&mut self, call_expr: &CallExpr) -> Result<Operand, CodeGenError> {
        let args = call_expr
            .args
            .iter()
            .map(|arg| self.generate_expr(arg))
            .collect::<Result<Vec<Operand>, CodeGenError>>()?;
        let args = args
            .iter()
            .map(|arg| format!("double {}", self.operand_to_string(arg)))
            .collect::<Vec<String>>()
            .join(", ");
        let result_register = self.next_counter().to_string();
        self.lines.push(format!(
            "%calltmp{} = call double @{} ({})",
            result_register, call_expr.callee, args
        ));
        Ok(Operand::Register(result_register))
    }

    fn generate_binary_expr(&mut self, expr: &BinaryExpr) -> Result<Operand, CodeGenError> {
        let lhs = &self.generate_expr(&expr.lhs)?;
        let lhs = self.operand_to_string(lhs);
        let rhs = &self.generate_expr(&expr.rhs)?;
        let rhs = self.operand_to_string(rhs);

        let mut result_register = self.next_counter().to_string();
        match expr.operator {
            OperatorKind::Add => self.lines.push(format!(
                "%addtmp{} = fadd double {}, {}",
                result_register, lhs, rhs
            )),
            OperatorKind::Sub => self.lines.push(format!(
                "%subtmp{} = fsub double {}, {}",
                result_register, lhs, rhs
            )),
            OperatorKind::Mul => self.lines.push(format!(
                "%multmp{} = fmul double {}, {}",
                result_register, lhs, rhs
            )),
            OperatorKind::Div => self.lines.push(format!(
                "%divtmp{} = fdiv double {}, {}",
                result_register, lhs, rhs
            )),
            OperatorKind::Eq
            | OperatorKind::NotEq
            | OperatorKind::LessThan
            | OperatorKind::LessThanEq
            | OperatorKind::GreaterThan
            | OperatorKind::GreaterThanEq => {
                let cond = match expr.operator {
                    OperatorKind::Eq => "oeq",
                    OperatorKind::NotEq => "one",
                    OperatorKind::LessThan => "olt",
                    OperatorKind::LessThanEq => "ole",
                    OperatorKind::GreaterThan => "ogt",
                    OperatorKind::GreaterThanEq => "oge",
                    _ => unreachable!(),
                };
                self.lines.push(format!(
                    "%cmptmp{} = fcmp {} double {}, {}",
                    result_register, cond, lhs, rhs
                ));
                let cmp_result = result_register;
                result_register = self.next_counter().to_string();
                self.lines.push(format!(
                    "%booltmp{} = uitofp i1 %{} to double",
                    result_register, cmp_result
                ));
            }
        };
        Ok(Operand::Register(result_register))
    }

    fn operand_to_string(&self, operand: &Operand) -> String {
        match operand {
            Operand::Value(value) => format!("{:.6}", value),
            Operand::Register(register) => format!("%{}", register),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn generate(input: &str) -> String {
        let mut lexer = Lexer::new(input.to_string());
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().expect("parse failed");
        let mut codegen = ModuleGen::new();
        codegen.generate(&program).expect("codegen failed")
    }

    #[test]
    fn generate_number_function() {
        let result = generate("def foo() 42");
        assert_eq!(
            result,
            "define double @foo() {\nret double 42.000000\n}"
        );
    }

    #[test]
    fn generate_binary_add() {
        let result = generate("def add(x, y) x + y");
        assert_eq!(
            result,
            "define double @add(double %x, double %y) {\n%0 = fadd double %x, %y\nret double %0\n}"
        );
    }

    #[test]
    fn generate_extern_and_call() {
        let result = generate("extern sin(x); def foo(x) sin(x)");
        assert_eq!(
            result,
            "declare double @sin (double)\ndefine double @foo(double %x) {\n%0 = call double @sin (double %x)\nret double %0\n}"
        );
    }
}
