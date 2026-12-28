# Como rodar codigos .rs

## Arquivo solto

Para rodar um arquivo solto qualquer, é preciso estar no diretorio do arquivo criado e compilar com

~~~ rust
rustc NomeDoArquivo.rs
~~~

E depois, para rodar o arquivo compilado

~~~ rust
./NomeDoArquivo
~~~
> Para windows, a barra é inversa \

Esse é o modo simples, feito para compilar manualmente arquivos soltos e visualizar seu retorno no terminal

## Projeto Cargo

No momento em que o projeto se torna maior, e acontece dependências, o ideal é criar um projeto rust, que ao compilar acopla tudo que é necessário para rodar

Para criar um novo projeto, basta digitar dentro do terminal no diretório reaiz
~~~ rust
cargo new NomeDoProjeto
~~~

O projeto foi criado, para poder programar, o programa principal é o main, localizado:
~~~ 
./NomeDoProjeto/src/main.rs
~~~

Para rodar o rustWorkspace (o projeto), é preciso estar dentro da pasta do projeto e compilar com o comando:

~~~ rust
cargo biuld
~~~

Feito isso pela primeira vez, vai ser criado a pasta ./target/debug/ que dentro contem o binario executavel, com o comando: 
~~~ rust
./NomeDoProjeto/target/debug/NomeDoprojeto
~~~

### ==  ATALHO ==
O Cargo pode compliar e executar com um único comando, de maneira mais simples:
~~~ rust
cargo run
~~~

E também pode formatar um arquivo que está ¨Desorganizado¨, com o comando:
~~~ rust
cargo fmt
~~~

## Projeto Cargo + watch

Existe uma ferramenta que conforme você altera o código e salva, ela vai automaticamente compilando e rodando, isso facilita para ver os erros e até realizar os testes.
Para instalar:

~~~ rust
// esteja na pasta raiz do projeto
cargo install cargo-watch
~~~

Uma vez instalado, para iniciar a compilacão a cada alteracão é

~~~ rust
cargo watch -x run
~~~
