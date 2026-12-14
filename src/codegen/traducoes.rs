//! As traduções: primeiro soma, `if` e `while`; depois as que seguem o mesmo molde.
//!
//! Ferramentas disponíveis em `self` (definidas em `gerador.rs`):
//!
//! - `self.expressao(e)?`: emite o cálculo de `e` e devolve o `Operando` com o resultado
//! - `self.comando(c)?`: emite o código de um comando ou de um bloco inteiro
//! - `self.novo_temp()`: devolve um nome novo, `temp1`, `temp2`...
//! - `self.novo_rotulo()`: devolve um nome novo, `L1`, `L2`...
//! - `self.emitir(instrucao)`: acrescenta uma `Instrucao` ao fim do programa

use super::gerador::{nao_suportado, Gerador};
use super::instrucao::{Instrucao, Op, Operando};
use crate::ir::ast::{Expression, Function, Statement, Type};

/// 2³². Os inteiros do R-Python têm 32 bits, então a diferença entre dois deles é sempre
/// menor do que isto, e os 64 bits do TAC comportam a soma.
const DOIS_A_32: i64 = 1 << 32;

impl Gerador {
    pub(super) fn binaria(
        &mut self,
        esquerda: &Expression,
        op: Op,
        direita: &Expression,
    ) -> Result<Operando, String> {
        let a = self.expressao(esquerda)?;
        let b: Operando = self.expressao(direita)?;
        let destino = self.novo_temp();

        self.emitir(Instrucao::Binaria {
            destino: destino.clone(),
            esquerda: (a),
            op,
            direita: (b),
        });

        Ok(Operando::Nome(destino))
    }

    pub(super) fn se(
        &mut self,
        condicao: &Expression,
        entao: &Statement,
        senao: Option<&Statement>,
    ) -> Result<(), String> {
        let c = self.expressao(condicao)?;

        let l1 = self.novo_rotulo();

        self.emitir(Instrucao::IfFalse {
            condicao: (c),
            rotulo: (l1.clone()),
        });
        self.comando(entao)?;

        match senao {
            Some(sn) => {
                let l2 = self.novo_rotulo();
                self.emitir(Instrucao::Goto {
                    rotulo: (l2.clone()),
                });
                self.emitir(Instrucao::Rotulo { nome: (l1.clone()) });
                self.comando(sn)?;
                self.emitir(Instrucao::Rotulo { nome: (l2.clone()) });
            }
            None => {
                self.emitir(Instrucao::Rotulo { nome: (l1) });
            }
        }

        Ok(())
    }

    pub(super) fn enquanto(
        &mut self,
        condicao: &Expression,
        corpo: &Statement,
    ) -> Result<(), String> {
        let l1 = self.novo_rotulo();
        let l2 = self.novo_rotulo();

        self.emitir(Instrucao::Rotulo { nome: (l1.clone()) });
        let c = self.expressao(condicao)?;
        self.emitir(Instrucao::IfFalse {
            condicao: (c),
            rotulo: (l2.clone()),
        });
        self.comando(corpo)?;
        self.emitir(Instrucao::Goto {
            rotulo: (l1.clone()),
        });

        self.emitir(Instrucao::Rotulo { nome: (l2.clone()) });

        Ok(())
    }

    /// Emite uma operação entre operandos já calculados.
    fn operar(&mut self, esquerda: Operando, op: Op, direita: Operando) -> Operando {
        let destino = self.novo_temp();
        self.emitir(Instrucao::Binaria {
            destino: destino.clone(),
            esquerda,
            op,
            direita,
        });
        Operando::Nome(destino)
    }

    // ----- comparações -----
    //
    // O TAC não tem comparação. Como numa CPU simples, a resposta sai da subtração: o sinal de
    // `a - b` diz qual é maior. A divisão inteira por 2³² transforma o sinal em 1 ou 0:
    //
    //     d = a - b
    //     s = d + 4294967296
    //     r = s / 4294967296      1 se a >= b, 0 se a < b

    fn nao_negativo(&mut self, a: Operando, b: Operando) -> Operando {
        let diferenca = self.operar(a, Op::Sub, b);
        let soma = self.operar(diferenca, Op::Add, Operando::Constante(DOIS_A_32));
        self.operar(soma, Op::Div, Operando::Constante(DOIS_A_32))
    }

    fn inverter(&mut self, valor: Operando) -> Operando {
        self.operar(Operando::Constante(1), Op::Sub, valor)
    }

    pub(super) fn maior_ou_igual(
        &mut self,
        a: &Expression,
        b: &Expression,
    ) -> Result<Operando, String> {
        let a = self.expressao(a)?;
        let b = self.expressao(b)?;
        Ok(self.nao_negativo(a, b))
    }

    /// `a <= b` é `b >= a`.
    pub(super) fn menor_ou_igual(
        &mut self,
        a: &Expression,
        b: &Expression,
    ) -> Result<Operando, String> {
        let a = self.expressao(a)?;
        let b = self.expressao(b)?;
        Ok(self.nao_negativo(b, a))
    }

    /// `a < b` é o contrário de `a >= b`.
    pub(super) fn menor(&mut self, a: &Expression, b: &Expression) -> Result<Operando, String> {
        let r = self.maior_ou_igual(a, b)?;
        Ok(self.inverter(r))
    }

    /// `a > b` é o contrário de `a <= b`.
    pub(super) fn maior(&mut self, a: &Expression, b: &Expression) -> Result<Operando, String> {
        let r = self.menor_ou_igual(a, b)?;
        Ok(self.inverter(r))
    }

    /// `a == b` é `a >= b` e `b >= a`; com 1 e 0, o "e" é uma multiplicação.
    pub(super) fn igual(&mut self, a: &Expression, b: &Expression) -> Result<Operando, String> {
        let a = self.expressao(a)?;
        let b = self.expressao(b)?;
        let maior = self.nao_negativo(a.clone(), b.clone());
        let menor = self.nao_negativo(b, a);
        Ok(self.operar(maior, Op::Mul, menor))
    }

    pub(super) fn diferente(&mut self, a: &Expression, b: &Expression) -> Result<Operando, String> {
        let r = self.igual(a, b)?;
        Ok(self.inverter(r))
    }

    // ----- and, or, not -----

    pub(super) fn nao(&mut self, expressao: &Expression) -> Result<Operando, String> {
        let valor = self.expressao(expressao)?;
        Ok(self.inverter(valor))
    }

    /// `and` com curto-circuito: basta um falso para saltar para o rótulo do falso.
    pub(super) fn e(&mut self, a: &Expression, b: &Expression) -> Result<Operando, String> {
        self.curto_circuito(a, b, false)
    }

    /// `or` é o espelho: basta um verdadeiro.
    pub(super) fn ou(&mut self, a: &Expression, b: &Expression) -> Result<Operando, String> {
        self.curto_circuito(a, b, true)
    }

    /// `decide` é o valor que, sozinho, define o resultado.
    fn curto_circuito(
        &mut self,
        a: &Expression,
        b: &Expression,
        decide: bool,
    ) -> Result<Operando, String> {
        let destino = self.novo_temp();
        let decidido = self.novo_rotulo();
        let fim = self.novo_rotulo();
        for lado in [a, b] {
            let condicao = self.expressao(lado)?;
            let rotulo = decidido.clone();
            self.emitir(if decide {
                Instrucao::If { condicao, rotulo }
            } else {
                Instrucao::IfFalse { condicao, rotulo }
            });
        }
        self.emitir(Instrucao::Copia {
            destino: destino.clone(),
            fonte: Operando::Booleano(!decide),
        });
        self.emitir(Instrucao::Goto {
            rotulo: fim.clone(),
        });
        self.emitir(Instrucao::Rotulo { nome: decidido });
        self.emitir(Instrucao::Copia {
            destino: destino.clone(),
            fonte: Operando::Booleano(decide),
        });
        self.emitir(Instrucao::Rotulo { nome: fim });
        Ok(Operando::Nome(destino))
    }

    // ----- elif -----

    /// `if a: .. elif b: .. else: ..` é um `if a` cujo `else` é outro `if`.
    pub(super) fn cadeia_de_ifs(
        &mut self,
        ramos: &[(Box<Expression>, Box<Statement>)],
        senao: Option<&Statement>,
    ) -> Result<(), String> {
        match ramos {
            [] => Ok(()),
            [(condicao, entao)] => self.se(condicao, entao, senao),
            [(condicao, entao), resto @ ..] => {
                let resto = Statement::IfChain {
                    branches: resto.to_vec(),
                    else_branch: senao.map(|s| Box::new(s.clone())),
                };
                self.se(condicao, entao, Some(&resto))
            }
        }
    }

    // ----- funções -----

    pub(super) fn funcao(&mut self, funcao: &Function) -> Result<(), String> {
        for parametro in &funcao.params {
            tipo_suportado(&parametro.argument_type)?;
        }
        if funcao.kind != Type::TVoid {
            tipo_suportado(&funcao.kind)?;
        }

        let nome = self.nome(&funcao.name);
        self.emitir(Instrucao::Rotulo { nome });
        for (i, parametro) in funcao.params.iter().enumerate() {
            let destino = self.nome(&parametro.argument_name);
            self.emitir(Instrucao::Copia {
                destino,
                fonte: Operando::Parametro(i),
            });
        }
        if let Some(corpo) = &funcao.body {
            self.comando(corpo)?;
        }
        // Sem isto, uma função `Unit` continuaria na função escrita logo abaixo.
        if funcao.kind == Type::TVoid {
            self.emitir(Instrucao::Return {
                valor: Operando::Constante(0),
            });
        }
        Ok(())
    }

    pub(super) fn chamada(
        &mut self,
        destino: Option<String>,
        nome: &str,
        argumentos: &[Expression],
    ) -> Result<(), String> {
        if !self.funcoes.contains(nome) {
            return nao_suportado(&format!(
                "chamar '{nome}', que não foi definida com def no programa"
            ));
        }
        // Todos os argumentos são calculados antes do primeiro `param`: em f(1, g(2)), o
        // `param` de g não pode se misturar com os de f.
        let mut valores = vec![];
        for argumento in argumentos {
            valores.push(self.expressao(argumento)?);
        }
        let n = valores.len();
        for fonte in valores {
            self.emitir(Instrucao::Param { fonte });
        }
        let funcao = self.nome(nome);
        self.emitir(Instrucao::Call { destino, funcao, n });
        Ok(())
    }
}

fn tipo_suportado(tipo: &Type) -> Result<(), String> {
    match tipo {
        Type::TInteger | Type::TBool => Ok(()),
        outro => nao_suportado(&format!("o tipo {outro}")),
    }
}
