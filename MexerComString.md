Para mexer com strings em rust, é até simples, existem diversas formas, mas vou anotar aqui as duas principais, que vou mais usar

~~~ rust
let mut s = String::new();
s.push_str("Dylan");
~~~
> aqui, eu criei uma variável s, e atribui para ela uma string, mas sem colocar nada na memoria ainda, esse é o caso que melhor cabe para quando precisamos esperar a entrada do usuário

=======
~~~ rust
let mut tbl = String::from("Nuvia");
~~~ 
> esse método permite criar a string já adicionando nela a sequência de caracteres que vai ser armazenados
