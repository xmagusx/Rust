// MaGus Project

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
    Terminal,
};
use std::{
    collections::HashMap,
    io::{self, BufRead, BufReader},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

struct RegistroComando {
    horario: String,
    usuario: String,
    comando: String,
    is_sudo: bool,
}

// Paleta de cores distintas para diferenciar múltiplos usuários
const PALETA_USUARIOS: [Color; 8] = [
    Color::Cyan,
    Color::Green,
    Color::Yellow,
    Color::Magenta,
    Color::LightBlue,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightMagenta,
];

// Retorna uma cor fixa para cada usuário (root ou elevações para root ficam em vermelho)
fn obter_cor_usuario(usuario: &str, mapa_cores: &mut HashMap<String, Color>) -> Color {
    if usuario == "root" || usuario.starts_with("root ") {
        return Color::Red;
    }
    if let Some(&cor) = mapa_cores.get(usuario) {
        return cor;
    }
    let indice = mapa_cores.len() % PALETA_USUARIOS.len();
    let nova_cor = PALETA_USUARIOS[indice];
    mapa_cores.insert(usuario.to_string(), nova_cor);
    nova_cor
}

fn main() -> Result<(), io::Error> {
    let (tx, rx) = mpsc::channel::<RegistroComando>();

    // Thread em segundo plano lendo o journalctl de todos os usuários
    thread::spawn(move || {
        let mut child = Command::new("journalctl")
            .args(["-f", "-t", "USER_CMD", "-n", "0", "-o", "short"])
            .stdout(Stdio::piped())
            .spawn()
            .expect("Falha ao iniciar journalctl.");

        let stdout = child.stdout.take().unwrap();
        let reader = BufReader::new(stdout);

        for line in reader.lines().map_while(Result::ok) {
            let horario = line
                .split_whitespace()
                .nth(2)
                .unwrap_or("--:--:--")
                .to_string();

            if let Some((antes_cmd, cmd)) = line.split_once("]: ") {
                let usuario = antes_cmd
                    .split('[')
                    .next()
                    .and_then(|s| s.split_whitespace().last())
                    .unwrap_or("desconhecido")
                    .to_string();

                let is_sudo = cmd.trim_start().starts_with("sudo") || cmd.trim_start().starts_with("su ");

                let _ = tx.send(RegistroComando {
                    horario,
                    usuario,
                    comando: cmd.to_string(),
                    is_sudo,
                });
            }
        }
    });

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut historico_comandos: Vec<RegistroComando> = Vec::new();
    let mut estado_lista = ListState::default();
    let mut usuarios_logados: Vec<(String, String)> = Vec::new(); // (usuario, terminal/IP)
    let mut mapa_cores: HashMap<String, Color> = HashMap::new();
    let mut ultimo_check_usuarios = Instant::now() - Duration::from_secs(10);

    loop {
        // 1. Atualiza lista de usuários logados e registra suas cores
        if ultimo_check_usuarios.elapsed() >= Duration::from_secs(3) {
            if let Ok(output) = Command::new("who").output() {
                let texto = String::from_utf8_lossy(&output.stdout);
                usuarios_logados.clear();

                for linha in texto.lines() {
                    let partes: Vec<&str> = linha.split_whitespace().collect();
                    if partes.len() >= 2 {
                        let user = partes[0].to_string();
                        let tty = partes[1].to_string();
                        // Garante que o usuário já receba uma cor ao logar
                        obter_cor_usuario(&user, &mut mapa_cores);
                        usuarios_logados.push((user, tty));
                    }
                }
            }
            ultimo_check_usuarios = Instant::now();
        }

        // 2. Recebe novos comandos e garante que o autor tenha uma cor atribuída
        while let Ok(registro) = rx.try_recv() {
            obter_cor_usuario(&registro.usuario, &mut mapa_cores);
            historico_comandos.push(registro);

            if historico_comandos.len() > 1000 {
                historico_comandos.remove(0);
            }
            estado_lista.select(Some(historico_comandos.len() - 1));
        }

        // 3. Desenha a interface
        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(25), Constraint::Percentage(75)])
                .split(f.area());

            // Painel Esquerdo: Usuários Logados (Legenda de Cores)
            let itens_usuarios: Vec<ListItem> = if usuarios_logados.is_empty() {
                vec![ListItem::new("Nenhum usuário TTY")]
            } else {
                usuarios_logados
                    .iter()
                    .map(|(user, tty)| {
                        let cor = obter_cor_usuario(user, &mut mapa_cores);
                        ListItem::new(Line::from(vec![
                            Span::styled("● ", Style::default().fg(cor)),
                            Span::styled(
                                user,
                                Style::default().fg(cor).add_modifier(Modifier::BOLD),
                            ),
                            Span::styled(format!(" ({})", tty), Style::default().fg(Color::DarkGray)),
                        ]))
                    })
                    .collect()
            };

            let lista_usuarios = List::new(itens_usuarios).block(
                Block::default()
                    .title(" Usuários Ativos ")
                    .borders(Borders::ALL),
            );
            f.render_widget(lista_usuarios, chunks[0]);

            // Painel Direito: Lista Cronológica com Cores por Usuário
            let itens_comandos: Vec<ListItem> = historico_comandos
                .iter()
                .map(|reg| {
                    let cor_usuario = obter_cor_usuario(&reg.usuario, &mut mapa_cores);
                    
                    // Se o usuário usou 'sudo', destaca o comando em vermelho para alertar elevação de privilégio
                    let estilo_comando = if reg.is_sudo {
                        Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(cor_usuario)
                    };

                    let linha = Line::from(vec![
                        Span::styled(format!("[{}] ", reg.horario), Style::default().fg(Color::DarkGray)),
                        Span::styled(
                            format!("{:<10} ", reg.usuario), // Alinha os nomes em colunas de 10 caracteres
                            Style::default().fg(cor_usuario).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled("❯ ", Style::default().fg(Color::DarkGray)),
                        Span::styled(&reg.comando, estilo_comando),
                    ]);
                    ListItem::new(linha)
                })
                .collect();

            let titulo_historico = format!(
                " Comandos Globais ao Vivo ({}) | 'c' limpar | 'q' sair ",
                historico_comandos.len()
            );

            let lista_comandos = List::new(itens_comandos)
                .block(Block::default().title(titulo_historico).borders(Borders::ALL))
                .highlight_style(Style::default().bg(Color::Rgb(30, 30, 40)));

            f.render_stateful_widget(lista_comandos, chunks[1], &mut estado_lista);
        })?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('c') => {
                        historico_comandos.clear();
                        estado_lista.select(None);
                    }
                    _ => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
