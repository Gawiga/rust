# Aprendendo Rust (para quem conhece C#)

Este guia apresenta a sintaxe e os conceitos fundamentais de Rust usando C# como ponto de comparação. A ideia é ajudar a ler e escrever programas pequenos antes de avançar para concorrência, macros e bibliotecas específicas.

## 1. Preparar o ambiente

Instale Rust pelo [rustup](https://www.rust-lang.org/tools/install). Os comandos mais usados são:

```sh
rustc --version
cargo new meu_projeto
cd meu_projeto
cargo run
cargo check
cargo test
```

`cargo` é o gerenciador de projetos e compilação, aproximadamente a combinação de `dotnet` e ferramentas de build. Um projeto binário tem `Cargo.toml` e `src/main.rs`. Para compilar e executar o arquivo principal, use `cargo run`.

```rust
fn main() {
    println!("Olá, Rust!");
}
```

`println!` é uma macro (o `!` sinaliza isso), não uma chamada de função comum. `;` encerra uma instrução.

## 2. Variáveis, mutabilidade e tipos

Variáveis são imutáveis por padrão. Use `mut` quando o valor precisar mudar:

```rust
let nome = "Ana";       // imutável
let mut idade = 30;      // mutável
idade += 1;
let altura: f64 = 1.72;  // anotação explícita de tipo
```

Em C#, uma declaração típica usa `var nome = "Ana";`; em Rust, `let` faz a declaração e o compilador normalmente infere o tipo. Para criar uma nova variável com o mesmo nome (inclusive com outro tipo), Rust permite *shadowing*:

```rust
let valor = "42";
let valor: i32 = valor.parse().expect("número inválido");
```

Tipos escalares comuns:

| Rust | Uso | Aproximação em C# |
|---|---|---|
| `i32`, `i64` | inteiros com sinal | `int`, `long` |
| `u32`, `u64` | inteiros sem sinal | `uint`, `ulong` |
| `f32`, `f64` | ponto flutuante | `float`, `double` |
| `bool` | verdadeiro/falso | `bool` |
| `char` | um valor Unicode | `char` (Rust representa um escalar Unicode) |
| `String` | texto alocado e modificável | `string` |
| `&str` | referência a texto | semelhante a uma visão/`string` não proprietária |

Rust exige conversões numéricas explícitas:

```rust
let inteiro: i32 = 10;
let decimal = inteiro as f64;
```

Tuplas agrupam valores de tipos possivelmente diferentes; arrays têm tamanho fixo:

```rust
let ponto: (i32, i32) = (3, 5);
println!("x = {}", ponto.0);
let dias: [i32; 3] = [30, 31, 28];
```

## 3. Strings

`String` possui o texto e pode crescer. `&str` é uma fatia emprestada de texto, muito usada como parâmetro:

```rust
let mut mensagem = String::from("Olá");
mensagem.push_str(", mundo");
let fatia: &str = &mensagem;
println!("{fatia}");
```

Em C#, `string` é um tipo de referência imutável cujo uso cotidiano esconde parte dessas distinções. Em Rust, a diferença entre `String` e `&str` informa quem possui os dados e por quanto tempo eles podem ser usados.

Strings não podem ser indexadas por posição como `texto[0]`, pois UTF-8 usa caracteres com tamanhos variáveis. Use `chars()` para percorrer valores Unicode ou trabalhe com fatias válidas.

## 4. Controle de fluxo

```rust
let temperatura = 22;
if temperatura > 25 {
    println!("quente");
} else if temperatura < 10 {
    println!("frio");
} else {
    println!("agradável");
}
```

A condição não usa parênteses obrigatórios e precisa ser `bool`. `if` também é uma expressão, então seus ramos podem produzir um valor:

```rust
let status = if temperatura >= 18 { "ok" } else { "frio" };
```

Laços:

```rust
for numero in 1..=3 { // inclui 3; 1..3 excluiria o limite superior
    println!("{numero}");
}

let mut contador = 0;
while contador < 3 {
    contador += 1;
}

loop {
    break; // encerra o loop
}
```

`for item in colecao` percorre itens. Para obter índice e valor, use `colecao.iter().enumerate()`.

## 5. Funções e expressões

```rust
fn somar(a: i32, b: i32) -> i32 {
    a + b // sem ;: esta expressão é o valor retornado
}

fn registrar(nome: &str) {
    println!("Usuário: {nome}");
}
```

Parâmetros e retorno precisam ter tipos declarados. Em C#, o exemplo equivalente seria `int Somar(int a, int b) => a + b;`. Em Rust, uma função sem retorno explícito retorna `()` (unidade, semelhante a `void`). `return valor;` existe, mas o retorno pela última expressão é idiomático.

## 6. Ownership: a regra central

Cada valor em Rust tem um dono. Quando o dono sai de escopo, o valor é liberado. Ao atribuir um tipo que possui dados, como `String`, a propriedade geralmente é movida:

```rust
let original = String::from("Rust");
let copia_de_referencia = original; // move a propriedade
// println!("{original}"); // erro: original não é mais válido
```

Isso evita cópias inesperadas e uso após liberação. Tipos simples como inteiros implementam `Copy`, então atribuições copiam o valor:

```rust
let a = 7;
let b = a;
println!("{a} e {b}");
```

Para duplicar explicitamente uma `String`, use `clone()`:

```rust
let a = String::from("oi");
let b = a.clone();
```

A regra lembra gerenciamento determinístico de recursos, mas o compilador aplica as regras sem coletor de lixo no caminho comum.

## 7. Referências e borrowing

Uma referência permite usar um valor sem tomar sua propriedade:

```rust
fn tamanho(texto: &String) -> usize {
    texto.len()
}

let nome = String::from("Lia");
println!("{}", tamanho(&nome));
println!("{nome}"); // continua válido
```

Prefira `&str` para parâmetros que só leem texto:

```rust
fn cumprimentar(nome: &str) {
    println!("Olá, {nome}");
}
```

Referências mutáveis permitem alterar o valor emprestado:

```rust
fn acrescentar_ponto(texto: &mut String) {
    texto.push('.');
}

let mut frase = String::from("Olá");
acrescentar_ponto(&mut frase);
```

Em um dado momento, Rust permite várias referências imutáveis ou uma referência mutável, mas não as duas formas ao mesmo tempo. Isso evita alterações concorrentes inesperadas. Referências também precisam não sobreviver ao valor apontado; o compilador verifica essas durações (lifetimes) na maioria dos casos sem anotação manual.

## 8. Structs e métodos

`struct` agrupa campos nomeados, parecido com uma classe de dados:

```rust
struct Pessoa {
    nome: String,
    idade: u8,
}

impl Pessoa {
    fn apresentar(&self) -> String {
        format!("{} tem {} anos", self.nome, self.idade)
    }

    fn fazer_aniversario(&mut self) {
        self.idade += 1;
    }
}

let mut pessoa = Pessoa { nome: String::from("Rui"), idade: 20 };
println!("{}", pessoa.apresentar());
pessoa.fazer_aniversario();
```

`impl` define métodos. `&self` empresta a instância para leitura; `&mut self` permite alterá-la; `self` pode consumir a instância. Rust não tem herança de classes. Composição e traits são usadas para compartilhar comportamento.

## 9. Enums e pattern matching

Enums podem carregar dados em cada variante, o que os torna úteis para modelar estados:

```rust
enum Forma {
    Circulo { raio: f64 },
    Retangulo { largura: f64, altura: f64 },
}

fn area(forma: &Forma) -> f64 {
    match forma {
        Forma::Circulo { raio } => std::f64::consts::PI * raio * raio,
        Forma::Retangulo { largura, altura } => largura * altura,
    }
}
```

`match` precisa cobrir todas as possibilidades. O compilador aponta variantes esquecidas. Para casos restantes, use `_ => ...`.

`Option<T>` representa a presença ou ausência de um valor, no lugar de `null` para muitos casos:

```rust
let resultado: Option<i32> = Some(10);
match resultado {
    Some(valor) => println!("{valor}"),
    None => println!("sem valor"),
}
```

Também é comum usar `if let Some(valor) = resultado { ... }` quando apenas uma variante importa. Não há `null` universal para referências seguras.

## 10. Coleções

Vetores (`Vec<T>`) crescem dinamicamente:

```rust
let mut numeros = vec![10, 20, 30];
numeros.push(40);
for numero in &numeros {
    println!("{numero}");
}
```

Mapa (`HashMap`) associa chaves a valores:

```rust
use std::collections::HashMap;

let mut idades = HashMap::new();
idades.insert(String::from("Ana"), 30);
if let Some(idade) = idades.get("Ana") {
    println!("{idade}");
}
```

`get` devolve `Option`, pois a chave pode não existir. Ao percorrer coleções, `&colecao` empresta elementos, enquanto `colecao` transfere a propriedade deles.

## 11. Erros: `Result` e `?`

Falhas esperadas são valores `Result<T, E>`: `Ok` contém sucesso e `Err` contém erro. Isso é semelhante a retornar um resultado explícito em C# ou lançar exceções, mas faz parte do tipo de retorno:

```rust
use std::fs;

fn ler_configuracao() -> Result<String, std::io::Error> {
    let conteudo = fs::read_to_string("config.txt")?;
    Ok(conteudo)
}

fn main() {
    match ler_configuracao() {
        Ok(texto) => println!("{texto}"),
        Err(erro) => eprintln!("Falha ao ler arquivo: {erro}"),
    }
}
```

`?` retorna o erro da função atual se houver falha; se der certo, extrai o valor. Para protótipos, `unwrap()` e `expect("mensagem")` interrompem o programa em caso de erro. Em código de aplicação, prefira tratar ou propagar o erro.

## 12. Traits e genéricos

Traits descrevem comportamento compartilhado, de modo semelhante a interfaces:

```rust
trait Descrevivel {
    fn descricao(&self) -> String;
}

struct Produto { nome: String }

impl Descrevivel for Produto {
    fn descricao(&self) -> String {
        format!("Produto: {}", self.nome)
    }
}
```

Genéricos permitem escrever funções para vários tipos. Um *trait bound* restringe quais tipos são aceitos:

```rust
fn maior<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
```

`PartialOrd` fornece comparação. Rust também permite sintaxe `impl Trait`, por exemplo `fn mostrar(item: &impl Descrevivel)`. Para quem vem de C#, pense em constraints de genéricos e interfaces, com diferenças na forma de despacho e implementação.

## 13. Módulos e visibilidade

Por padrão, itens são privados. `pub` os torna acessíveis de fora do módulo:

```rust
mod calculadora {
    pub fn dobro(valor: i32) -> i32 {
        valor * 2
    }
}

fn main() {
    println!("{}", calculadora::dobro(4));
}
```

`use` traz um caminho para o escopo atual (`use std::collections::HashMap;`). Em projetos maiores, módulos podem ser organizados em arquivos e pastas; `mod` declara a estrutura e `pub` controla a API visível.

## 14. Macros e formatação

Macros como `println!`, `vec!` e `format!` expandem código durante a compilação. Formatação interpolada aceita nomes de variáveis:

```rust
let nome = "Bia";
let pontos = 8;
println!("{nome} fez {pontos} pontos");
let resumo = format!("{nome}: {pontos}");
```

Uma macro não é apenas uma função com pontuação diferente: ela pode aceitar e expandir estruturas de código que funções comuns não podem.

## 15. Um exemplo completo

Este exemplo reúne função, vetor, referência, `Option` e `Result`:

```rust
fn primeiro_par(numeros: &[i32]) -> Option<i32> {
    for numero in numeros {
        if numero % 2 == 0 {
            return Some(*numero);
        }
    }
    None
}

fn main() {
    let numeros = vec![3, 7, 12, 15];
    match primeiro_par(&numeros) {
        Some(valor) => println!("Primeiro par: {valor}"),
        None => println!("Não há número par"),
    }
}
```

`&[i32]` é uma fatia emprestada, que aceita uma visão de uma sequência de inteiros. `*numero` desreferencia a referência para copiar o `i32`.

## 16. Resumo mental para C#

- `let` declara; use `mut` para permitir reatribuição/alteração.
- Tipos são inferidos quando possível, mas parâmetros e retornos de funções são explícitos.
- `String` possui texto; `&str` empresta uma fatia de texto.
- Atribuições podem mover a propriedade; use referências (`&T`, `&mut T`) para emprestar.
- `Option<T>` substitui muitos usos de `null`; `Result<T, E>` torna falhas explícitas.
- `struct` define dados e `impl` define métodos; `enum` representa alternativas.
- `match` exige tratamento completo dos casos.
- `trait` descreve comportamento; `impl Trait for Tipo` fornece implementação.
- Cargo gerencia projeto, dependências, compilação e testes.

## Próximos passos

1. Crie um projeto com `cargo new exercicios`.
2. Reescreva exemplos pequenos de C# em Rust: conversor de temperatura, lista de tarefas e leitura de arquivo.
3. Use `cargo check` com frequência para receber feedback rápido do compilador.
4. Consulte a [The Rust Programming Language](https://doc.rust-lang.org/book/) para aprofundar ownership, lifetimes, traits e concorrência.
