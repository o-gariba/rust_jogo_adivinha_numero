# Jogo de Adivinhação em Rust

Este é um jogo simples de adivinhação escrito em Rust, onde o programa gera um número aleatório e o usuário tenta adivinhá-lo. O código demonstra vários conceitos fundamentais da linguagem Rust.

## Conceitos Chave

### 1. Importando Bibliotecas (`use`)

O código começa importando as bibliotecas necessárias:

```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;
```

- **`std::io`**: Para lidar com entrada e saída (I/O), como ler a entrada do usuário.
- **`std::cmp::Ordering`**: Para comparar dois valores. `Ordering` é um enum com as variantes `Less`, `Greater`, e `Equal`.
- **`rand::Rng`**: Um trait que define métodos para geradores de números aleatórios.

### 2. A Função `main`

A função `main` é o ponto de entrada de todo programa em Rust:

```rust
fn main() {
    // ... código aqui ...
}
```

### 3. Imprimindo na Tela (`println!`)

`println!` é uma macro que imprime texto na tela. O `!` indica que é uma macro e não uma função.

```rust
println!("_-_-_- Tente adivinhar o número");
```

### 4. Variáveis e Mutabilidade (`let` e `mut`)

Em Rust, as variáveis são imutáveis por padrão. Para torná-las mutáveis, usamos a palavra-chave `mut`.

- **Variável Imutável**:

```rust
let numero_secreto = rand::thread_rng().gen_range(1..=100);
```

- **Variável Mutável**:

```rust
let mut palpite = String::new();
```

### 5. Gerando um Número Aleatório

Para gerar um número aleatório, usamos a crate `rand`.

```rust
let numero_secreto = rand::thread_rng().gen_range(1..=100);
```

- **`rand::thread_rng()`**: Cria um gerador de números aleatórios que é local para o thread atual.
- **`.gen_range(1..=100)`**: Gera um número aleatório no intervalo de 1 a 100 (inclusivo).

### 6. Loop Infinito (`loop`)

O `loop` cria um loop infinito, que continuará até que seja explicitamente interrompido com a palavra-chave `break`.

```rust
loop {
    // ... código do loop ...
}
```

### 7. Lendo a Entrada do Usuário

O código a seguir lê a entrada do usuário do terminal:

```rust
let mut palpite = String::new();

io::stdin()
    .read_line(&mut palpite)
    .expect("Falha ao ler entrada");
```

- **`String::new()`**: Cria uma nova string vazia.
- **`io::stdin()`**: Retorna um handle para a entrada padrão do terminal.
- **`.read_line(&mut palpite)`**: Lê a entrada do usuário e a anexa à variável `palpite`.
- **`.expect("...")`**: Trata possíveis erros. Se `read_line` retornar um erro, o programa entrará em pânico e exibirá a mensagem fornecida.

### 8. Shadowing e Conversão de Tipo

Rust permite "sombrear" (shadowing) uma variável, o que significa que podemos declarar uma nova variável com o mesmo nome de uma anterior. Isso é útil para converter um valor de um tipo para outro.

```rust
let palpite: u32 = match palpite.trim().parse() {
    Ok(num) => num,
    Err(_) => continue,
};
```

- **`palpite.trim()`**: Remove espaços em branco do início e do fim da string.
- **`.parse()`**: Converte a string em outro tipo, neste caso, `u32` (um inteiro de 32 bits sem sinal). `parse` retorna um enum `Result`, que pode ser `Ok` (sucesso) ou `Err` (erro).

### 9. Tratamento de Erros com `match`

O `match` é usado para controlar o fluxo do programa com base em padrões. Aqui, ele é usado para tratar o `Result` retornado por `parse`.

```rust
let palpite: u32 = match palpite.trim().parse() {
    Ok(num) => num,
    Err(_) => continue,
};
```

- **`Ok(num)`**: Se a conversão for bem-sucedida, o valor convertido é atribuído a `num` e, em seguida, a `palpite`.
- **`Err(_)`**: Se a conversão falhar (por exemplo, se o usuário digitar "abc"), o `continue` faz com que o loop pule para a próxima iteração.

### 10. Comparando Valores com `match`

O `match` também é usado para comparar o palpite do usuário com o número secreto.

```rust
match palpite.cmp(&numero_secreto) {
    Ordering::Less => println!("O NÚMERO SORTEADO É MAIOR"),
    Ordering::Greater => println!("O NÚMERO SORTEADO É MENOR"),
    Ordering::Equal => {
        println!("ACERTOOOU!");
        break;
    }
}
```

- **`palpite.cmp(&numero_secreto)`**: Compara `palpite` com `numero_secreto` e retorna uma das variantes do enum `Ordering`.
- **`Ordering::Less`**: Se o palpite for menor.
- **`Ordering::Greater`**: Se o palpite for maior.
- **`Ordering::Equal`**: Se o palpite for igual. Neste caso, o programa imprime uma mensagem de sucesso e o `break` encerra o loop.
