# Sobre o Projeto

O Repositorio LearnRust se trata de uma galeria de códigos que mesclara os estudos de Rust juntamente com a prática de Git e GitHub. 
O projeto consite em criar um CRUD em rust e disponibilizar de 3 maneiras diferentes, utilizando brantchs para separar e deixar o projeto melhor organizado. 

### Sem IA

Bom, claro que hoje em dia é inviável fazer codígos sem usar IA, e por isso eu estou me propondo a realizar esse projeto com o máximo de aprendizado pautado em conteudo humano, e sem usar ia para gerar nenhuma linha direta no código, quando eu utilizar IA, será como um buscador de informações na internet, ou para gerar codigos como uma LMM, e eu interpreto e reescrevo manualmente no arquivo .rs, deixando sinalizado com "//Asst. por IA" em cima do bloco lógico.


> [!NOTE]
> O por que disso: Sem ter muito haver com o projeto em sí, quero deixar claro meu entendimento sobre a importância da IA para a produtividade na área da TI, mas sei reconhecer que para um iniciante, depender de IA é a pior escolha profissional, por isso esse projeto existe.

## CRUD

O projeto será bem simples, vai ser um mini sistema bancário, deve ser armazenado:
1. Nome do cliente;
2. CPF do cliente;
3. ID gerado automaticamente;
3. Saldo do cliente; 
4. Senha de transação, mas que esteja "criptografada".

Busco apenas aprender a relacionar e manipular os tipos de dados em Rust. 

### Create:
Ao criar um cliente, devo pedir obrigatoriamente o Nome, CPF e Senha. O ID deve ser gerado internamente, e o saldo caso não informado, incia com R$ 0,00. 
A senha deve ser 6 digitos numerais, mas não deve ser armazenada dessa maneira, será necessário guardar a operação aritmetica: 
~~~
(senha + 64 * 256) / 128  
~~~

E para validar que o usuário está inserindo a senha correta, fazer a mesma operação para validar se a entrada bate com o valor armazenado. 

### Read:
O usuário pode solicitar a visualização de seus dados baseado em seu CPF ou Nome completo, e deve deverá inserir a senha de transação para validar sua identidade. isso será considerado o acesso à conta.

### Update:
Ao acessar a conta, o usuário pode fazer o saque ou deposito de valores, sendo impossivél ter uma conta com valores negativos. 
O único dado pessoal passivel de alteração é o nome. 

### Delete: 
O usuário logado em sua conta tem o direito de solicitar a exclusão de sua conta e seus dados. Caso possua valor em conta, será necessário a confirmação de que está ciente que os valores será perdido. 

## Os 3 modelos

com o objetivo de explorar ao máximo o nivel basico de rust, vou fazer 3 implementações que vai dificultando o nivel, e me permitirá desenvolver habilidades em áreas diferentes.

### Terminal sem persistencia

O nivel basico, será um crud feito com um arquivo, dados armazenados em vetor e tudo do basico da matéria de algoritmos.

### TUI com persistencia por arquivos

Será importante para aprender como mexer e desenvolver com interfaces de terminal, e começar a ler e escrever aquivos, assim consigo fazer uma persistencia simulada.

### GUI com persistencia por banco de dados

O nivel final será uma aplicação com banco de dados e uma interface grafica, hoje ainda não consigo nem conceber como fazer, mas irei, e sem IA!
