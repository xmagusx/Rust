fn main() {
    let subjects: [(&str, i32); 7] = [
        ("Matemática", 10),
        ("Física", 6),
        ("Química", 4),
        ("Português", 7),
        ("Biologia", 8),
        ("Geografia", 3),
        ("História", 9)
    ];

    for (subject, grade) in subjects {
        let message = match grade {
            ..5 => "Você precisa estudar mais!",
            5..=7 => "É...Talvez você consiga passar de ano.",
            _ => "Parabéns! Você é um gênio!",
        };

        println!("{}: {} - {}", subject, grade, message);
    }
}

