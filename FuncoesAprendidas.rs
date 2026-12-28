use std::io;

fn main() {
    println!("======= Banco Central ========");
    println!();
    println!("Como deseja acessar sua conta: ");
    println!("1 - CPF");
    println!("2 - Nome completo");

    //tupla para armazenar varias informacoes de tipo diferentes
    let numbers = (1, 2, 3);
    println!("{:?}",numbers.0);

    //array
    let numeros = [4, 5, 6];
    println!("{:?}", numeros);

    //strings finalmente
    let mut s = String::new();
    s.push_str("Dylan");

    println!("{s}");

    let mut tbl = String::from("Nuvia");
    println!("{tbl}");

    //entrada do terminal
    println!("Qual seu nome?");
    let mut entrada = String::new();

    io::stdin().read_line(&mut entrada);
    println!("Olá {entrada}");

    println!();
}
