use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
   println!("_-_-_- Tente adivinhar o número");

   let numero_secreto = rand::rng().random_range(1..=100);

   loop{
       println!("Digite o seu palpite.");

       let mut palpite = String::new();

       io::stdin()
           .read_line(&mut palpite)
           .expect("Falha ao ler entrada");

       // let palpite: u32 = palpite.trim().parse().expect("Por favor, digite um número!");
       let palpite: u32 = match palpite.trim().parse() {
           Ok(num) => num,
           Err(_) => continue,
       };

       match palpite.cmp(&numero_secreto) {
           Ordering::Less => println!("O NÚMERO SORTEADO É MAIOR"),
           Ordering::Greater => println!("O NÚMERO SORTEADO É MENOR"),
           Ordering::Equal =>  {
               println!("ACERTOOOU!");
               break;
           }
       }
    }
}
