use std::io;

fn main() {
    println!("Digite o seu nome para ver suas notas:");

    let mut nome = String::new();
    io::stdin()
        .read_line(&mut nome)
        .expect("Erro ao ler o nome");

    let nome = nome.trim();

    println!("\nOlá, {}! Qual matéria você quer consultar?", nome);
    println!("Opções: Matemática, Física, Química, Português, Biologia, Geografia, História");

    let mut escolha_disciplina = String::new();
    io::stdin()
        .read_line(&mut escolha_disciplina)
        .expect("Erro ao ler a matéria");

    let escolha_disciplina = escolha_disciplina.trim();

    let disciplina: [(&str, i32); 7] = [
        ("Matemática", 10),
        ("Física", 6),
        ("Química", 4),
        ("Português", 7),
        ("Biologia", 8),
        ("Geografia", 3),
        ("História", 9)
    ];

    let mut verifica_materia: bool = false;

    for (materia, notas) in disciplina {
        // Ignora letras maiúsculas e minúsculas na comparação
        if materia.to_lowercase() == escolha_disciplina.to_lowercase() {
            let mensagem = match notas {
                ..5 => "Você precisa estudar mais!",
                5..=7 => "É...Talvez você consiga passar de ano.",
                _ => "Parabéns! Você é um gênio!",
            };

            println!("\n{}: {} - {}", materia, notas, mensagem);
            verifica_materia = true;
        }
    }

    if !verifica_materia {
        println!("\nMatéria não encontrada. Verifique se digitou corretamente!");
    }
}
