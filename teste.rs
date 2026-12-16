fn main() {
    let dias_semana = vec!["Segunda-feira", "Terça-feira", "Quarta-feira", "Quinta-feira", "Sexta-feira", "Sábado", "Domingo"];
    
    for dia in &dias_semana {
        println!("{}: Dia útil", dia);
    }
}   