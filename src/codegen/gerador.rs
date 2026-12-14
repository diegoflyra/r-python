//! A parte comum da geração: temporários, rótulos, nomes e o despacho de cada nó da AST.

use super::instrucao::{Instrucao, Op, Operando};
use crate::ir::ast::{Expression, Function, Statement};
use std::collections::{HashMap, HashSet};

/// Palavras do TAC que não podem ser nome de variável, mais o rótulo de entrada.
const RESERVADAS: [&str; 9] = [
    "goto", "if", "ifFalse", "param", "call", "return", "true", "false", "main",
];

pub struct Gerador {
    instrucoes: Vec<Instrucao>,
    temporarios: usize,
    rotulos: usize,
    /// nome no R-Python → nome no TAC
    nomes: HashMap<String, String>,
    nomes_usados: HashSet<String>,
    pub(super) funcoes: HashSet<String>,
}

impl Gerador {
    pub fn novo() -> Self {
        Gerador {
            instrucoes: vec![],
            temporarios: 0,
            rotulos: 0,
            nomes: HashMap::new(),
            nomes_usados: HashSet::new(),
            funcoes: HashSet::new(),
        }
    }

    // ----- ferramentas usadas por todas as traduções -----

    /// Acrescenta uma instrução ao fim do programa. A ordem das chamadas é a ordem do código.
    pub(super) fn emitir(&mut self, instrucao: Instrucao) {
        // O leitor do TAC aceita só um número negativo por linha: `t = -5 * -3` é recusado.
        if let Instrucao::Binaria {
            destino,
            esquerda: Operando::Constante(a),
            op,
            direita: direita @ Operando::Constante(b),
        } = &instrucao
        {
            if *a < 0 && *b < 0 {
                let temp = self.novo_temp();
                self.instrucoes.push(Instrucao::Copia {
                    destino: temp.clone(),
                    fonte: Operando::Constante(*a),
                });
                self.instrucoes.push(Instrucao::Binaria {
                    destino: destino.clone(),
                    esquerda: Operando::Nome(temp),
                    op: *op,
                    direita: direita.clone(),
                });
                return;
            }
        }
        self.instrucoes.push(instrucao);
    }

    /// Um nome de temporário que ainda não foi usado: `temp1`, `temp2`...
    pub(super) fn novo_temp(&mut self) -> String {
        self.temporarios += 1;
        format!("temp{}", self.temporarios)
    }

    /// Um nome de rótulo que ainda não foi usado: `L1`, `L2`...
    pub(super) fn novo_rotulo(&mut self) -> String {
        self.rotulos += 1;
        format!("L{}", self.rotulos)
    }

    /// O nome de uma variável ou função no TAC, que só aceita letras e dígitos:
    /// `make_adder` vira `makeAdder`.
    pub(super) fn nome(&mut self, original: &str) -> String {
        if let Some(nome) = self.nomes.get(original) {
            return nome.clone();
        }
        let mut base = String::new();
        for parte in original.split('_').filter(|p| !p.is_empty()) {
            let mut letras = parte.chars();
            match letras.next() {
                Some(primeira) if !base.is_empty() => base.push(primeira.to_ascii_uppercase()),
                Some(primeira) => base.push(primeira),
                None => {}
            }
            base.extend(letras);
        }
        if !base.starts_with(|c: char| c.is_ascii_alphabetic()) {
            base.insert(0, 'v');
        }
        let mut nome = base.clone();
        while RESERVADAS.contains(&nome.as_str())
            || nome_do_gerador(&nome)
            || self.nomes_usados.contains(&nome)
        {
            nome.push('v');
        }
        self.nomes_usados.insert(nome.clone());
        self.nomes.insert(original.to_string(), nome.clone());
        nome
    }

    // ----- programa -----

    /// As funções vêm antes, e os comandos soltos viram o corpo de `main`.
    pub fn programa(mut self, comandos: &[Statement]) -> Result<Vec<Instrucao>, String> {
        let mut funcoes: Vec<&Function> = vec![];
        let mut principal: Vec<&Statement> = vec![];
        for comando in comandos {
            match comando {
                Statement::FuncDef(funcao) => funcoes.push(funcao),
                outro => principal.push(outro),
            }
        }
        for funcao in &funcoes {
            if !self.funcoes.insert(funcao.name.clone()) {
                return Err(format!(
                    "duas funções com o nome '{}' ainda não são suportadas em TAC",
                    funcao.name
                ));
            }
        }
        for funcao in funcoes {
            self.funcao(funcao)?;
        }
        self.emitir(Instrucao::Rotulo {
            nome: "main".to_string(),
        });
        for comando in principal {
            self.comando(comando)?;
        }
        self.emitir(Instrucao::Return {
            valor: Operando::Constante(0),
        });
        Ok(self.instrucoes)
    }

    // ----- expressões: emitem o cálculo e devolvem onde o resultado ficou -----

    pub(super) fn expressao(&mut self, expressao: &Expression) -> Result<Operando, String> {
        match expressao {
            // Constantes e variáveis não geram instrução: já são um operando.
            Expression::CInt(n) => Ok(Operando::Constante(i64::from(*n))),
            Expression::CTrue => Ok(Operando::Booleano(true)),
            Expression::CFalse => Ok(Operando::Booleano(false)),
            Expression::Var(nome) if self.funcoes.contains(nome) => {
                nao_suportado("usar uma função como valor")
            }
            Expression::Var(nome) => Ok(Operando::Nome(self.nome(nome))),

            Expression::Add(a, b) => self.binaria(a, Op::Add, b),
            Expression::Sub(a, b) => self.binaria(a, Op::Sub, b),
            Expression::Mul(a, b) => self.binaria(a, Op::Mul, b),
            Expression::Div(a, b) => self.binaria(a, Op::Div, b),

            Expression::EQ(a, b) => self.igual(a, b),
            Expression::NEQ(a, b) => self.diferente(a, b),
            Expression::GTE(a, b) => self.maior_ou_igual(a, b),
            Expression::LTE(a, b) => self.menor_ou_igual(a, b),
            Expression::LT(a, b) => self.menor(a, b),
            Expression::GT(a, b) => self.maior(a, b),

            Expression::And(a, b) => self.e(a, b),
            Expression::Or(a, b) => self.ou(a, b),
            Expression::Not(e) => self.nao(e),

            Expression::FuncCall(nome, argumentos) => {
                let destino = self.novo_temp();
                self.chamada(Some(destino.clone()), nome, argumentos)?;
                Ok(Operando::Nome(destino))
            }

            Expression::CReal(_) => nao_suportado("Real"),
            Expression::CString(_) => nao_suportado("String"),
            Expression::Lambda(_)
            | Expression::IndirectCall(_, _)
            | Expression::FunctionValue(_) => nao_suportado("closures"),
            Expression::ListValue(_) | Expression::Tuple(_) => nao_suportado("listas e tuplas"),
            _ => nao_suportado("esta expressão"),
        }
    }

    // ----- comandos: só emitem -----

    pub(super) fn comando(&mut self, comando: &Statement) -> Result<(), String> {
        match comando {
            Statement::VarDeclaration(nome, valor)
            | Statement::ValDeclaration(nome, valor)
            | Statement::Assignment(nome, valor) => {
                let fonte = self.expressao(valor)?;
                let destino = self.nome(nome);
                self.emitir(Instrucao::Copia { destino, fonte });
                Ok(())
            }
            Statement::Block(comandos) => {
                for comando in comandos {
                    self.comando(comando)?;
                }
                Ok(())
            }
            Statement::Sequence(primeiro, segundo) => {
                self.comando(primeiro)?;
                self.comando(segundo)
            }

            Statement::IfThenElse(condicao, entao, senao) => {
                self.se(condicao, entao, senao.as_deref())
            }
            Statement::IfChain {
                branches,
                else_branch,
            } => self.cadeia_de_ifs(branches, else_branch.as_deref()),
            Statement::While(condicao, corpo) => self.enquanto(condicao, corpo),

            Statement::Return(valor) => {
                let valor = self.expressao(valor)?;
                self.emitir(Instrucao::Return { valor });
                Ok(())
            }
            Statement::ExprStmt(expressao) => match expressao.as_ref() {
                // O retorno não é usado, então a chamada não precisa de destino.
                Expression::FuncCall(nome, argumentos) => self.chamada(None, nome, argumentos),
                outra => self.expressao(outra).map(|_| ()),
            },

            Statement::FuncDef(_) => nao_suportado("função dentro de outro bloco"),
            Statement::For(..) => nao_suportado("for"),
            Statement::Break | Statement::Continue => nao_suportado("break e continue"),
            Statement::Assert(..)
            | Statement::AssertTrue(..)
            | Statement::AssertFalse(..)
            | Statement::AssertEQ(..)
            | Statement::AssertNEQ(..)
            | Statement::AssertFails(..)
            | Statement::TestDef(..)
            | Statement::ModTestDef(..) => nao_suportado("testes e asserts"),
            _ => nao_suportado("este comando"),
        }
    }
}

pub(super) fn nao_suportado<T>(recurso: &str) -> Result<T, String> {
    Err(format!("ainda não suportado em TAC: {recurso}"))
}

/// `temp1`, `L1`...: nomes que o próprio gerador cria.
fn nome_do_gerador(nome: &str) -> bool {
    ["temp", "L"].iter().any(|prefixo| {
        nome.strip_prefix(prefixo)
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_sao_validos_no_tac_e_nao_se_repetem() {
        let mut g = Gerador::novo();
        assert_eq!(g.nome("x"), "x");
        assert_eq!(g.nome("make_adder"), "makeAdder");
        assert_eq!(g.nome("makeAdder"), "makeAdderv");
        assert_eq!(g.nome("make_adder"), "makeAdder");
        assert_eq!(g.nome("_"), "v");
        assert_eq!(g.nome("_1"), "v1");
        assert_eq!(g.nome("goto"), "gotov");
        assert_eq!(g.nome("temp1"), "temp1v");
        assert_eq!(g.nome("L2"), "L2v");
        assert_eq!(g.nome("temperatura"), "temperatura");
    }
}
