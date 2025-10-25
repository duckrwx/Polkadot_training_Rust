use std::collections::HashMap;
use color_eyre::eyre::{Result, WrapErr};
fn _q1() -> std::io::Result<()> { 
    let arquivo = std::fs::read_to_string("dados.txt")?;
    println!("Conteúdo: {arquivo}");
    Ok(())
}

fn _q2() -> Result<i32, Box<dyn std::error::Error>> {
    let numero = "abc"
    .parse::<i32>()?;
    Ok(numero)
}

fn _extrair_email(dados: &HashMap<String, String>) -> Result<String, String> { 
    let email = dados
        .get("nome")
        .cloned()
        .ok_or("Resultado nao encontrado")?;
    Ok(email)
}

fn _q04() -> Result<u32, String>{
    let idade = "20"
        .parse::<u32>()
        .map_err(|e| format!("Erro ao converter idade: {e}"));
    idade
}

fn _q05() -> std::io::Result<()> {
    let conteudo = std::fs::read_to_string("dados.txt")?;
    println!("Conteúdo: {conteudo}");
    Ok(())
}

fn _q06(nome: Option<&str>) -> Result<&str, String> {
    let s = nome
        .ok_or_else(|| format!("Nome não fornecido"))?;
    Ok(s)
}

fn _carregar_config() -> Result<(), AppError> {
    let s = std::fs::read_to_string("dados.txt")?;
    println!("Conteúdo: {s}");
    Ok(())
}

// #[derive(Debug)]
// enum AppError {
//     Io(std::io::Error),
//     ParseInt(std::num::ParseIntError),
// }
// impl From<std::io::Error> for AppError {
//     fn from(err: std::io::Error) -> Self {
//         Self::Io(err)
//     }
// }
// impl From<std::num::ParseIntError> for AppError {
//     fn from(err: std::num::ParseIntError) -> Self {
//         Self::ParseInt(err)
//     }
// }
use thiserror::Error;
#[derive(Debug, Error)]
enum AppError {
    #[error("Erro de IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("Erro de ParseInt: {0}")]
    ParseInt(#[from] std::num::ParseIntError),
    #[error("Erro eyre: {0}")]
    Eyre(#[from] eyre::Report),
}
trait Arquivo {
    fn ler(&self) -> Result<String, AppError>;
    fn prs(&self) -> Result<i32, AppError>;
}
impl Arquivo for String {
    fn ler(&self) -> Result<String, AppError> {
        let conteudo = std::fs::read_to_string(self)?;
        Ok(conteudo)
    }

    fn prs(&self) -> Result<i32, AppError> {
        let numero = self
            .parse::<i32>()?;
        Ok(numero)
    }
}
trait ColorExt<T> {
    fn colorir(self) -> Self;
}
impl<T> ColorExt<T> for Result<T, AppError> {
    fn colorir(self) -> Self {
        let s = self.wrap_err("Erro: ")?;
        Ok(s)
    }
}
    // }
    // let mut dado = HashMap::new();
    // dado.insert("nome".to_string(), "João".to_string());
    // match extrair_email(&dado) {
    //     Ok(email) => println!("Email extraído com sucesso: {email}"),
    //     Err(e) => eprintln!("Erro ao extrair o email: {e}"),
    // }
    // match q04() {
    //     Ok(idade) => println!("Idade convertida com sucesso: {idade}"),
    //     Err(e) => eprintln!("Erro ao converter a idade: {e}"),
    // }
    // match q05() {
    //     Ok(_) => println!("Arquivo lido com sucesso."),
    //     Err(e) => eprintln!("Erro ao ler o arquivo: {}", e),
    // }
    // match q06(Some("Alice")) {
    //     Ok(nome) => println!("Nome fornecido: {nome}"),
    //     Err(e) => eprintln!("Erro: {e}"),
    // }
    // match _q07() {
    //     Ok(_) => println!("Arquivo lido com sucesso."),
    //     Err(e) => eprintln!("Erro ao ler o arquivo: {}", e),
    // }
fn main() -> Result<(), AppError> {    
    color_eyre::install()?;
    let path = String::from("dados.txt");
    match path.ler().colorir() {
        Ok(conteudo) =>{
            println!("Testando parse...");
            match conteudo.prs().colorir() {
                Ok(num) => println!("Número convertido com sucesso: {num}"),
                Err(e) => eprintln!("Erro ao converter o número: {e:?}"),
            }
        },
        Err(e) => eprintln!("Erro ao ler o arquivo: {e:?}"), 
    }
    Ok(())
}

