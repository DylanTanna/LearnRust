use std::io;
use std::io::Write;

//O bloco de struct foi ensinado por IA - o debug serve para o compilador entender como imprimir,
// e eu poder usar o {:?} que é uma funcao de debug
#[derive(Debug)]
struct Cliente{
    nome: String,
    cpf: String,
    saldo: i64,
    id: u64,
}

//=============================================================

fn converter_to_centavos(valor_string: &str) -> Option<i64>
{
    let mut valor_saque: i64;
    let mut return_box: Option<i64> = None;
    let valor_string = valor_string.trim();

    match valor_string.split_once(','){
        Some((inteiros, centavos)) => {
            if centavos.len() == 1{

                let entrada: String = valor_string.trim().chars().filter(|c| *c != ',').collect();
                valor_saque = entrada.trim().parse().ok()?;
                valor_saque = valor_saque * 10;
                return_box = Some(valor_saque);

            }else if centavos.len() == 2{

                let entrada: String = valor_string.trim().chars().filter(|c| *c != ',').collect();
                valor_saque = entrada.trim().parse().ok()?;
                return_box = Some(valor_saque);

            }else {
                //entrada invalida
                return None;
            }
        }None => {
            valor_saque = valor_string.trim().parse().ok()?;
            valor_saque = valor_saque * 100;
            return_box = Some(valor_saque);
        }
    }

    return_box
}

//=============================================================

fn criar_conta(contas: &mut Vec<Cliente>, num_id: &mut u64){
    let mut nome_completo = String::new();
    let mut cpf_entrada = String::new();

    //ler nome e tirar o /n no final
    print!("\nDigite seu nome completo para cadastro: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut nome_completo);
    let nome_completo: String = nome_completo.trim().to_string();

    print!("\nDigite o seu CPF: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut cpf_entrada);
    let cpf_validado: String = cpf_entrada.trim().chars().filter(|c| *c != '.' && *c != '-').collect();

    let id: u64 = *num_id;

    let conta_criada = Cliente {
        nome: nome_completo,
        cpf: cpf_validado,
        saldo: 0,
        id: id,
    };
    *num_id += 1;

    contas.push(conta_criada);
}

//=============================================================

fn find_conta_cpf(cpf: &str, contas: &Vec<Cliente>) -> Option<usize>{

    let mut posicao: Option<usize> = None; //ensinado por IA - esse Option cria uma caixa que pode ser um numero ou None

    for i in 0..contas.len(){
        if contas[i].cpf == cpf{
            posicao = Some(i); //achou, e agora coloca em posicao o i
            break;
        }
    }

    posicao
}

//=============================================================

fn sacar_valor(conta: &mut Cliente){

    let mut entrada = String::new();

    if conta.saldo == 0{
        println!("A conta não possui saldo para ser sacado!");
        println!("Tente realizar um depósito antes de sacar");
        return;
    }
    println!("Qual valor deseja sacar?");
    print!(": ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut entrada);

    let valor_saque:i64 = match converter_to_centavos(&entrada){
        Some(n) => n,
        None => {
            println!("valor inválido");
            return;
        }
    };

    if conta.saldo - valor_saque >= 0{
        conta.saldo -= valor_saque;
        println!("Saque realizado com sucesso");
    }else{
        println!("A conta não possui saldo suficiente para sacar esse valor!");
        println!("Tente realizar um depósito antes de sacar");
    }

}

//=============================================================

fn depositar_valor(conta: &mut Cliente){

    let mut entrada = String::new();

    println!("Qual valor deseja depositar?");
    print!(": ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut entrada);

    let valor_deposito:i64 = match converter_to_centavos(&entrada){
        Some(n) => n,
        None => {
            println!("valor inválido");
            return;
        }
    };

    conta.saldo += valor_deposito;
    println!("Deposito realizado com sucesso");
    println!("Saldo após a operação: {},{:02}", conta.saldo / 100, conta.saldo % 100);
}

//=============================================================

fn find_conta_nome(nome: &str, contas: &Vec<Cliente>) -> Option<usize>{

    let mut posicao: Option<usize> = None; //ensinado por IA - esse Option cria uma caixa que pode ser um numero ou None

    for i in 0..contas.len(){
        if contas[i].nome.to_lowercase() == nome.to_lowercase(){
            posicao = Some(i); //achou, e agora coloca em posicao o i
            break;
        }
    }

    posicao
}

//=============================================================
fn entrar_na_conta(conta: &mut Cliente){

    let mut continuar_logado: u32 = 1;


    println!("=========");
    println!("\n\nBem Vindo à sua conta {}", conta.nome);

    while continuar_logado == 1{
        let mut acao_na_conta = String::new();
        println!("\n{} - Saldo atual: R${},{:02}", conta.id, conta.saldo / 100, conta.saldo % 100); //os centavos sao calculados separados por serem i32

        println!("\nO que deseja realizar - ");
        println!("- Saque");
        println!("- Depósito");
        println!("- Sair");
        print!("Digite a palavra: ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut acao_na_conta);
        let acao_na_conta: String = acao_na_conta.trim().to_lowercase();

        if acao_na_conta == "saque" {

            sacar_valor(conta);

        }else if  acao_na_conta == "deposito" || acao_na_conta == "depósito"{

            depositar_valor(conta);

        }else if acao_na_conta == "sair"{
            println!("\n============");
            println!("Até a próxima");
            return;
        }else {
            println!("Entrada Invalida");
        }
    }
}

//=============================================================

fn main() {
    println!("======= Banco Central ========\n");

    let mut flag = 1;
    let mut contas: Vec<Cliente> = Vec::new();
    let mut contador_id: u64 = 1050;

    while flag == 1
    {
        println!("\nO que deseja fazer: \n");
        println!("1 - Acessar uma conta já cadastrada");
        println!("2 - Criar uma nova conta");
        println!("0 - Sair");
        print!(": ");
        io::stdout().flush().unwrap();

        let mut escolha = String::new();
        io::stdin().read_line(&mut escolha);
        let escolha: i32 = escolha.trim().parse().expect("Digite um valor de entrada válido");

        if escolha == 0
        {
            flag = 0;
        }

        // ====== Acessar uma conta =======
        else if escolha == 1
        {
            println!("\n\nComo deseja acessar sua conta: ");
            println!("1 - CPF");
            println!("2 - Nome completo");
            print!(": ");
            io::stdout().flush().unwrap();


            let mut modo_acesso = String::new();
            io::stdin().read_line(&mut modo_acesso);
            //Trecho ensinado por IA - como ler um número pelo terminal
            let modo_acesso: i32 = modo_acesso.trim().parse().expect("Digite um valor de entrada válido");
            //trim é para tirar o /n no final
            // parse muda o tipo para um outro, o i32 que decalrei explicitamente para a nova variavel
            // expect é try catch.


            if modo_acesso == 1
            {
                println!("\nDigite o CPF (com ou sem pontuação)");
                print!(": ");
                io::stdout().flush().unwrap();

                let mut cpf = String::new();
                io::stdin().read_line(&mut cpf);
                // trecho ensinado por IA - como validar o cpf e deitar somente os numeros
                let cpf: String = cpf.trim().chars().filter(|c| *c != '.' && *c != '-').collect();
                // chars faz um contador da posicao do char, ele anda caracter por catacter
                // filter vai verificar os caracteres e aprovar (passar) somente os que nao sao . ou -
                // collect vai juntar todos os que passaram e devolver para a variavel que esta recebendo a funcao
                //
                // Então:
                // "711.455-03/n"
                // trim(): transforma em "711.455-03"
                // chars() cria uma lista de interacao
                // 1 vez: pega 7
                //  filter(): é diferente de . ou - ? aprovado
                //  collect(): cpf agora tem "7"
                // 2 vez: pega 1
                //  filter(): é diferente de . ou - ? aprovado
                //  collect(): cpf agora tem "71"
                //
                // .... assim por diante

                if cpf.len() == 11 && cpf.chars().all(|c| c.is_ascii_digit())
                {
                    //CPF valido
                    match find_conta_cpf(&cpf, &contas)
                    {
                        Some(p) =>
                        {
                            //achou uma conta com o CPF na posicao p
                            entrar_na_conta(&mut contas[p]);
                        } None =>
                        {
                            println!("Nenhuma conta foi localizada");
                        }
                    }

                }else
                {
                    println!("CPF invalido");
                }
            }else if modo_acesso == 2
            {
                //acesso via nome completo
                let mut nome_completo = String::new();

                print!("Digite seu nome completo: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut nome_completo);
                let nome_completo: String = nome_completo.trim().to_string();

                match find_conta_nome(&nome_completo, &contas)
                {
                    Some(p) =>
                    {
                        //achou uma conta com o CPF na posicao p
                        entrar_na_conta(&mut contas[p]);
                    } None =>
                    {
                        println!("Nenhuma conta foi localizada");
                    }
                }

            }else
            {
                println!("A entrada é invalida \n\n");
            }

     // ====== Criar uma conta =======

        }else if escolha == 2
        {
            criar_conta(&mut contas, &mut contador_id);
            println!("{:?}", contas);
        } else {
            println!("Entrada não reconhecida, tente novamente");
        }
    }

    println!();
}
