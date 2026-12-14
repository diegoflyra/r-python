//! Traduz programas pequenos e compara o texto do TAC gerado com o esperado.

use r_python::codegen::gerar;
use r_python::ir::ast::Statement;
use r_python::parser::parse;

fn ler(fonte: &str) -> Vec<Statement> {
    let (resto, programa) = parse(fonte).expect("o parser recusou o programa");
    assert!(resto.trim().is_empty(), "o parser não leu: {resto}");
    programa
}

fn confere(fonte: &str, esperado: &str) {
    let obtido =
        gerar(&ler(fonte)).unwrap_or_else(|erro| panic!("\n\n{erro}\n\nprograma:\n{fonte}\n"));
    assert!(
        obtido == esperado,
        "\n\nprograma:\n{fonte}\n\nesperado:\n{esperado}\nobtido:\n{obtido}"
    );
}

fn recusa(fonte: &str, trecho: &str) {
    let erro = gerar(&ler(fonte)).expect_err("deveria ser recusado");
    assert!(erro.contains(trecho), "mensagem inesperada: {erro}");
}

// ----- passo 0: o que já vem pronto -----

#[test]
fn passo0_constantes_e_copias() {
    confere(
        "val x = 7; val y = x; val b = True; val n = -5;",
        "main:
    x = 7
    y = x
    b = true
    n = -5
    return 0
",
    );
}

#[test]
fn passo0_chamada_de_funcao() {
    confere(
        "def segundo(a: Int, b: Int) -> Int: return b; end; val r = segundo(1, 2);",
        "segundo:
    a = @parameter0
    b = @parameter1
    return b
main:
    param 1
    param 2
    temp1 = call segundo, 2
    r = temp1
    return 0
",
    );
}

#[test]
fn passo0_comparacao() {
    confere(
        "val a = 1; val b = 2; val r = a >= b;",
        "main:
    a = 1
    b = 2
    temp1 = a - b
    temp2 = temp1 + 4294967296
    temp3 = temp2 / 4294967296
    r = temp3
    return 0
",
    );
}

#[test]
fn passo0_and() {
    confere(
        "val a = True; val b = False; val r = a and b;",
        "main:
    a = true
    b = false
    ifFalse a goto L1
    ifFalse b goto L1
    temp1 = true
    goto L2
L1:
    temp1 = false
L2:
    r = temp1
    return 0
",
    );
}

// ----- passo 1: soma e as outras operações -----

#[test]
fn passo1_texto_do_exemplo() {
    confere(
        "val x = 1; val y = 2; val r = x + y * 2;",
        "main:
    x = 1
    y = 2
    temp1 = y * 2
    temp2 = x + temp1
    r = temp2
    return 0
",
    );
}

#[test]
fn passo1_quatro_operacoes() {
    confere(
        "val a = 17; val s = a + 5; val d = a - 5; val m = a * 5; val q = a / 5;",
        "main:
    a = 17
    temp1 = a + 5
    s = temp1
    temp2 = a - 5
    d = temp2
    temp3 = a * 5
    m = temp3
    temp4 = a / 5
    q = temp4
    return 0
",
    );
}

#[test]
fn passo1_contas_dos_dois_lados() {
    confere(
        "val a = 4; val r = (a + 1) * (a - 2);",
        "main:
    a = 4
    temp1 = a + 1
    temp2 = a - 2
    temp3 = temp1 * temp2
    r = temp3
    return 0
",
    );
}

// ----- passo 2: if -----

#[test]
fn passo2_texto_do_exemplo() {
    confere(
        "val c = True; var x = 0; if c: x = 1; else: x = 2; end;",
        "main:
    c = true
    x = 0
    ifFalse c goto L1
    x = 1
    goto L2
L1:
    x = 2
L2:
    return 0
",
    );
}

#[test]
fn passo2_if_sem_else() {
    confere(
        "val c = True; var x = 0; if c: x = 1; end; val depois = x;",
        "main:
    c = true
    x = 0
    ifFalse c goto L1
    x = 1
L1:
    depois = x
    return 0
",
    );
}

#[test]
fn passo2_elif() {
    confere(
        "val a = False; val b = True; var x = 0; if a: x = 1; elif b: x = 2; else: x = 3; end;",
        "main:
    a = false
    b = true
    x = 0
    ifFalse a goto L1
    x = 1
    goto L2
L1:
    ifFalse b goto L3
    x = 2
    goto L4
L3:
    x = 3
L4:
L2:
    return 0
",
    );
}

// ----- passo 3: while -----

#[test]
fn passo3_texto_do_exemplo() {
    confere(
        "var c = True; while c: c = False; end;",
        "main:
    c = true
L1:
    ifFalse c goto L2
    c = false
    goto L1
L2:
    return 0
",
    );
}

#[test]
fn passo3_condicao_calculada_dentro_do_laco() {
    confere(
        "var i = 3; while i > 0: i = i - 1; end;",
        "main:
    i = 3
L1:
    temp1 = 0 - i
    temp2 = temp1 + 4294967296
    temp3 = temp2 / 4294967296
    temp4 = 1 - temp3
    ifFalse temp4 goto L2
    temp5 = i - 1
    i = temp5
    goto L1
L2:
    return 0
",
    );
}

// ----- passo 4: tudo junto -----

#[test]
fn passo4_fatorial() {
    confere(
        "def fatorial(n: Int) -> Int: if n <= 1: return 1; end; return n * fatorial(n - 1); end; val r = fatorial(5);",
        "fatorial:
    n = @parameter0
    temp1 = 1 - n
    temp2 = temp1 + 4294967296
    temp3 = temp2 / 4294967296
    ifFalse temp3 goto L1
    return 1
L1:
    temp5 = n - 1
    param temp5
    temp4 = call fatorial, 1
    temp6 = n * temp4
    return temp6
main:
    param 5
    temp7 = call fatorial, 1
    r = temp7
    return 0
",
    );
}

#[test]
fn passo4_nomes_com_sublinhado() {
    confere(
        "def ao_dobro(um_n: Int) -> Int: return um_n * 2; end; val meu_r = ao_dobro(4);",
        "aoDobro:
    umN = @parameter0
    temp1 = umN * 2
    return temp1
main:
    param 4
    temp2 = call aoDobro, 1
    meuR = temp2
    return 0
",
    );
}

// ----- o que fica de fora é recusado -----

#[test]
fn recusa_o_que_nao_tem_traducao() {
    recusa("val x = 1.5;", "Real");
    recusa("val x = \"oi\";", "String");
    recusa("val x = [1, 2];", "listas");
    recusa("val f = lambda (x: Int) -> Int: return x end;", "closures");
    recusa("print(1);", "print");
    recusa("for i in [1, 2]: val x = i; end;", "for");
    recusa("def f(x: Real) -> Int: return 1; end;", "Real");
    recusa(
        "def f(x: Int) -> Int: return x; end; def f(x: Boolean) -> Int: return 1; end;",
        "duas funções",
    );
}

#[test]
fn recusa_programa_com_erro_de_tipo() {
    recusa("val x = 1 and True;", "[Type Error]");
}
