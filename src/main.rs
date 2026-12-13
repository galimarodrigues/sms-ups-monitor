mod monitor;
mod protocol;
mod storage;
#[cfg(target_os = "macos")]
mod transport;
#[cfg(target_os = "linux")]
#[path = "transport_linux.rs"]
mod transport;

use clap::{Parser, Subcommand};
use std::{net::IpAddr, path::PathBuf, process::ExitCode, time::Duration};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Identifica a interface USB do nobreak.
    Probe,
    /// Consulta uma amostra de telemetria.
    Read {
        /// Mostra os dados recebidos no stderr.
        #[arg(long)]
        trace: bool,
    },
    /// Coleta continuamente e disponibiliza o painel web.
    Serve {
        /// Endereço de escuta do painel (padrão: somente local).
        #[arg(long, default_value = "127.0.0.1")]
        listen: IpAddr,
        /// Porta HTTP do painel.
        #[arg(long, default_value_t = 8787, value_parser = clap::value_parser!(u16).range(1..))]
        port: u16,
        /// Arquivo SQLite com o histórico.
        #[arg(long, default_value = "sms-ups-monitor.sqlite3")]
        db: PathBuf,
        /// Intervalo em segundos entre uma leitura e a próxima.
        #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u64).range(2..=3600))]
        interval: u64,
    },
}

async fn run() -> Result<(), String> {
    match Cli::parse().command {
        Command::Probe => println!("{}", transport::probe()?),
        Command::Read { trace } => {
            let reading = transport::Cypress::open()?.read(trace)?;
            println!("Tensão de entrada: {:.1} V", reading.input_voltage());
            println!("Tensão de saída:   {:.1} V", reading.output_voltage());
            println!("Frequência saída:  {:.1} Hz", reading.output_frequency());
            println!("Temperatura:       {:.1} °C", reading.temperature());
        }
        Command::Serve {
            listen,
            port,
            db,
            interval,
        } => {
            monitor::serve(listen, port, &db, Duration::from_secs(interval)).await?;
        }
    }
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Erro: {error}");
            ExitCode::FAILURE
        }
    }
}
