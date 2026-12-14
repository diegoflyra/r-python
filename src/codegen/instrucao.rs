//! As instruções do TAC e como cada uma vira texto.

use std::fmt;

/// O que pode aparecer do lado direito de uma instrução.
#[derive(Debug, PartialEq, Clone)]
pub enum Operando {
    Nome(String),
    Constante(i64),
    Booleano(bool),
    Parametro(usize),
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Instrucao {
    /// `L1:`
    Rotulo { nome: String },
    /// `x = y`
    Copia { destino: String, fonte: Operando },
    /// `t = a + b`
    Binaria {
        destino: String,
        esquerda: Operando,
        op: Op,
        direita: Operando,
    },
    /// `goto L1`
    Goto { rotulo: String },
    /// `if c goto L1`
    If { condicao: Operando, rotulo: String },
    /// `ifFalse c goto L1`
    IfFalse { condicao: Operando, rotulo: String },
    /// `param x`
    Param { fonte: Operando },
    /// `t = call f, 2` ou `call f, 2`
    Call {
        destino: Option<String>,
        funcao: String,
        n: usize,
    },
    /// `return x`
    Return { valor: Operando },
}

impl fmt::Display for Operando {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Operando::Nome(nome) => write!(f, "{nome}"),
            Operando::Constante(n) => write!(f, "{n}"),
            Operando::Booleano(b) => write!(f, "{b}"),
            Operando::Parametro(n) => write!(f, "@parameter{n}"),
        }
    }
}

impl fmt::Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Op::Add => "+",
            Op::Sub => "-",
            Op::Mul => "*",
            Op::Div => "/",
        })
    }
}

impl fmt::Display for Instrucao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Rótulos ficam na margem; as outras instruções, recuadas.
        if let Instrucao::Rotulo { nome } = self {
            return write!(f, "{nome}:");
        }
        f.write_str("    ")?;
        match self {
            Instrucao::Rotulo { .. } => Ok(()),
            Instrucao::Copia { destino, fonte } => write!(f, "{destino} = {fonte}"),
            Instrucao::Binaria {
                destino,
                esquerda,
                op,
                direita,
            } => write!(f, "{destino} = {esquerda} {op} {direita}"),
            Instrucao::Goto { rotulo } => write!(f, "goto {rotulo}"),
            Instrucao::If { condicao, rotulo } => write!(f, "if {condicao} goto {rotulo}"),
            Instrucao::IfFalse { condicao, rotulo } => {
                write!(f, "ifFalse {condicao} goto {rotulo}")
            }
            Instrucao::Param { fonte } => write!(f, "param {fonte}"),
            Instrucao::Call {
                destino: Some(destino),
                funcao,
                n,
            } => write!(f, "{destino} = call {funcao}, {n}"),
            Instrucao::Call {
                destino: None,
                funcao,
                n,
            } => write!(f, "call {funcao}, {n}"),
            Instrucao::Return { valor } => write!(f, "return {valor}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nome(n: &str) -> Operando {
        Operando::Nome(n.to_string())
    }

    #[test]
    fn cada_instrucao_vira_uma_linha_de_texto() {
        let casos = [
            (Instrucao::Rotulo { nome: "L1".into() }, "L1:"),
            (
                Instrucao::Copia {
                    destino: "x".into(),
                    fonte: Operando::Parametro(0),
                },
                "    x = @parameter0",
            ),
            (
                Instrucao::Binaria {
                    destino: "temp1".into(),
                    esquerda: nome("a"),
                    op: Op::Div,
                    direita: Operando::Constante(2),
                },
                "    temp1 = a / 2",
            ),
            (
                Instrucao::IfFalse {
                    condicao: Operando::Booleano(true),
                    rotulo: "L1".into(),
                },
                "    ifFalse true goto L1",
            ),
            (
                Instrucao::Call {
                    destino: None,
                    funcao: "f".into(),
                    n: 2,
                },
                "    call f, 2",
            ),
        ];
        for (instrucao, texto) in casos {
            assert_eq!(instrucao.to_string(), texto);
        }
    }
}
