//! Geração de código de três endereços (TAC) a partir da AST.
//!
//! Só o básico é suportado: `Int`, `Boolean`, variáveis, aritmética, comparações,
//! `and`/`or`/`not`, `if`, `while` e funções com nome. O resto é recusado com uma mensagem.
//!
//! - `instrucao`: as instruções do TAC e como cada uma vira texto
//! - `gerador`: temporários, rótulos, nomes e o `match` que escolhe a tradução
//! - `traducoes`: soma, `if`, `while`, comparações, operadores lógicos e funções

mod gerador;
pub mod instrucao;
mod traducoes;

use crate::environment::environment::Environment;
use crate::ir::ast::{Statement, Type};
use crate::type_checker::statement_type_checker::check_stmt;

/// Verifica os tipos do programa e devolve o TAC correspondente, uma instrução por linha.
pub fn gerar(programa: &[Statement]) -> Result<String, String> {
    let mut env: Environment<Type> = Environment::new();
    for comando in programa {
        env = check_stmt(comando.clone(), &env)?;
    }
    let instrucoes = gerador::Gerador::novo().programa(programa)?;
    Ok(instrucoes.iter().map(|i| format!("{i}\n")).collect())
}
