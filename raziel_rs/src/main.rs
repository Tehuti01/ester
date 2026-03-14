mod palette;
mod tools;
mod agent;
mod skills;
mod vfs;
mod harness;
mod vault;
mod kb;
mod auth;
mod token_tracker;
mod db;
mod notification;

use palette::Palette;
use agent::AgentExecutor;
use agent::memory::Memory;
use std::{io, time::{Duration, Instant}, sync::Arc, fs::OpenOptions, io::Write};
use sysinfo::{System, CpuRefreshKind, RefreshKind, MemoryRefreshKind};
use ratatui::{
    backend::CrosstermBackend,
    widgets::{Block, Borders, Paragraph, BorderType, List, ListItem},
    layout::{Layout, Constraint, Direction, Alignment},
    style::{Style, Modifier, Color},
    Terminal,
    Frame,
    text::{Line, Span, Text},
};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen, Clear, ClearType},
};
use tokio::sync::Mutex;
use auth::{AuthManager, UserSession};
use token_tracker::{TokenTracker, TaskTokenUsage};
use db::RazielDB;
use notification::NotificationManager;

const PHI: f64 = 1.618033988749895;
const SECRET_KEY: &str = "7531";

fn log_error(msg: &str) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open("raziel_errors.log") {
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(file, "[{}] ERROR: {}", timestamp, msg);
    }
}

fn log_info(msg: &str) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open("raziel.log") {
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(file, "[{}] INFO: {}", timestamp, msg);
    }
}

fn setup_panic_handler() {
    std::panic::set_hook(Box::new(|panic_info| {
        let msg = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic".to_string()
        };
        let location = if let Some(loc) = panic_info.location() {
            format!("{}:{}:{}", loc.file(), loc.line(), loc.column())
        } else {
            "unknown".to_string()
        };
        log_error(&format!("PANIC at {}: {}", location, msg));
    }));
}

struct App {
    memory: Arc<Memory>,
    pulse: f64,
    input: String,
    active_pane: usize,
    executor: Arc<AgentExecutor>,
    scheduler: Arc<Mutex<agent::scheduler::SovereignScheduler>>,
    sys: System,
    cpu_usage: f32,
    mem_usage: f32,
    cpu_history: Vec<u64>,
    mem_history: Vec<u64>,
    is_busy: Arc<Mutex<bool>>,
    start_time: Instant,
    auth_manager: Arc<AuthManager>,
    user_session: Arc<Mutex<Option<UserSession>>>,
    token_tracker: Arc<TokenTracker>,
    db: Arc<RazielDB>,
    notifications: Arc<NotificationManager>,
    current_task_tokens: Arc<Mutex<TaskTokenUsage>>,
    is_paused: Arc<Mutex<bool>>,
    is_infinite_mode: Arc<Mutex<bool>>,
    loop_detection: Arc<Mutex<Vec<String>>>,
    context_window: Vec<String>,
    todo_items: Vec<(String, bool)>,
    show_todo: bool,
    auto_accept: bool,
    mcp_config: String,
    request_count: Arc<Mutex<u32>>,
    last_minute_requests: Arc<Mutex<Vec<chrono::DateTime<chrono::Local>>>>,
    credits: Arc<Mutex<f64>>,
}

impl App {
    fn new() -> Self {
        let db = Arc::new(RazielDB::new().expect("Failed to initialize database"));
        let auth_manager = Arc::new(AuthManager::new(db.clone()));
        let token_tracker = Arc::new(TokenTracker::new(db.clone()));
        let notifications = Arc::new(NotificationManager::new());
        
        let mut executor = AgentExecutor::new("RAZIEL_CORE");
        let memory = executor.memory.clone();
        let scheduler = executor.scheduler.clone();

        executor.register_tool(Box::new(crate::tools::ReadFileTool));
        executor.register_tool(Box::new(crate::tools::WriteFileTool));
        executor.register_tool(Box::new(crate::tools::ShellTool));
        executor.register_tool(Box::new(crate::tools::SearchReplaceTool));
        executor.register_tool(Box::new(crate::tools::GrepSearchTool));
        executor.register_tool(Box::new(crate::tools::ListDirTool));
        executor.register_tool(Box::new(crate::tools::GetSymbolsTool));
        executor.register_tool(Box::new(crate::tools::AnalyzeDepsTool));
        executor.register_tool(Box::new(crate::tools::GitStatusTool));
        executor.register_tool(Box::new(crate::tools::GitDiffTool));
        executor.register_tool(Box::new(crate::tools::HttpRequestTool));
        executor.register_tool(Box::new(crate::tools::RunTestsTool));
        executor.register_tool(Box::new(crate::tools::LintCheckTool));
        executor.register_tool(Box::new(crate::tools::FormatCodeTool));
        executor.register_tool(Box::new(crate::tools::VaultSetTool));
        executor.register_tool(Box::new(crate::tools::VaultGetTool));
        executor.register_tool(Box::new(crate::tools::KbSearchTool));
        executor.register_tool(Box::new(crate::tools::VfsSnapshotTool));
        executor.register_tool(Box::new(crate::tools::VfsRollbackTool));
        executor.register_tool(Box::new(crate::tools::ExplainCodeTool));
        executor.register_tool(Box::new(crate::tools::GenerateTodoTool));
        executor.register_tool(Box::new(crate::tools::SystemInfoTool));
        executor.register_tool(Box::new(crate::tools::FindLargeFilesTool));
        executor.register_tool(Box::new(crate::tools::CheckPortTool));
        executor.register_tool(Box::new(crate::tools::HuggingFaceScraperTool));
        executor.register_tool(Box::new(crate::tools::McpBridgeTool));
        executor.register_tool(Box::new(crate::tools::PhiRatioAnalyzerTool));
        executor.register_tool(Box::new(crate::tools::TailWindOptimizerTool));
        executor.register_tool(Box::new(crate::tools::AskUser));

        if let Ok(entries) = std::fs::read_dir("skills") {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    if let Ok(skill) = crate::skills::Skill::load(entry.path()) {
                        executor.register_skill(skill);
                    }
                }
            }
        }
        if let Ok(entries) = std::fs::read_dir("raziel_rs/skills") {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    if let Ok(skill) = crate::skills::Skill::load(entry.path()) {
                        executor.register_skill(skill);
                    }
                }
            }
        }

        let executor_arc = Arc::new(executor);
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(MemoryRefreshKind::everything()),
        );
        sys.refresh_all();

        Self {
            memory, pulse: 0.0, input: String::new(), active_pane: 0, executor: executor_arc, scheduler, sys,
            cpu_usage: 0.0, mem_usage: 0.0,
            cpu_history: vec![0; 50], mem_history: vec![0; 50],
            is_busy: Arc::new(Mutex::new(false)),
            start_time: Instant::now(),
            auth_manager, user_session: Arc::new(Mutex::new(None)),
            token_tracker, db, notifications,
            current_task_tokens: Arc::new(Mutex::new(TaskTokenUsage::default())),
            is_paused: Arc::new(Mutex::new(false)),
            is_infinite_mode: Arc::new(Mutex::new(false)),
            loop_detection: Arc::new(Mutex::new(Vec::new())),
            context_window: Vec::new(),
            todo_items: Vec::new(),
            show_todo: false,
            auto_accept: false,
            mcp_config: String::new(),
            request_count: Arc::new(Mutex::new(0)),
            last_minute_requests: Arc::new(Mutex::new(Vec::new())),
            credits: Arc::new(Mutex::new(0.0)),
        }
    }

    fn refresh_sys(&mut self) {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.cpu_usage = self.sys.global_cpu_usage();
        self.mem_usage = (self.sys.used_memory() as f32 / self.sys.total_memory() as f32) * 100.0;
        self.cpu_history.push(self.cpu_usage as u64);
        if self.cpu_history.len() > 50 { self.cpu_history.remove(0); }
        self.mem_history.push(self.mem_usage as u64);
        if self.mem_history.len() > 50 { self.mem_history.remove(0); }
    }

    fn authenticate(&self, input: &str) -> bool {
        if input == SECRET_KEY {
            let session = UserSession {
                user_id: "secret_user".to_string(),
                email: "secret@key.access".to_string(),
                name: "Key Access User".to_string(),
                is_premium: true,
                credits: 100.0,
            };
            *self.user_session.blocking_lock() = Some(session);
            *self.credits.blocking_lock() = 100.0;
            log_info("Authenticated via secret key");
            return true;
        }
        false
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    setup_panic_handler();
    log_info("RAZIEL starting up...");
    
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    execute!(stdout, Clear(ClearType::All))?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    
    // Draw initial frame
    let logs_copy = app.memory.logs.lock().await.clone();
    terminal.draw(|f| ui(f, &mut app, &logs_copy, false, false))?;
    drop(logs_copy);
    
    app.executor.ignite_swarm().await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    // Draw again after swarm init
    let logs_copy = app.memory.logs.lock().await.clone();
    terminal.draw(|f| ui(f, &mut app, &logs_copy, false, false))?;
    
    app.memory.push("* RAZIEL TACTICAL CONSOLE v15.0".into(), Palette::GOLD_BRIGHT).await;
    app.memory.push("+=============================================================================+".into(), Palette::GREY_SOFT).await;
    app.memory.push("| AUTHENTICATE: Enter secret key [7531] |".into(), Palette::GREY_LIGHT).await;
    app.memory.push("+=============================================================================+".into(), Palette::GREY_SOFT).await;
    app.memory.push("| SYSTEM READY > AWAITING DIRECTIVE... |".into(), Palette::PHOSPHOR).await;
    
    log_info("Terminal UI initialized");

    let tick_rate = Duration::from_millis(100);
    let mut last_tick = Instant::now();
    let mut ctrl_c_count = 0;

    let initial_logs = app.memory.logs.lock().await.clone();
    terminal.draw(|f| ui(f, &mut app, &initial_logs, false, false))?;
    drop(initial_logs);

    loop {
        let logs_copy = { app.memory.logs.lock().await.clone() };
        let is_busy = { *app.is_busy.lock().await };
        let is_paused = { *app.is_paused.lock().await };
        
        terminal.draw(|f| ui(f, &mut app, &logs_copy, is_busy, is_paused))?;

        let elapsed = last_tick.elapsed();
        let timeout = if elapsed < Duration::from_millis(50) {
            Duration::from_millis(50).checked_sub(elapsed).unwrap_or(Duration::from_millis(1))
        } else {
            tick_rate.checked_sub(elapsed).unwrap_or_else(|| Duration::from_millis(1))
        };

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('c') if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => {
                            ctrl_c_count += 1;
                            if ctrl_c_count >= 2 {
                                *app.user_session.lock().await = None;
                                app.memory.push("| LOGOUT: Session terminated |".into(), Palette::CRIMSON).await;
                                ctrl_c_count = 0;
                            }
                        }
                        KeyCode::Char('q') => break,
                        KeyCode::Char('p') => {
                            let mut paused = app.is_paused.lock().await;
                            *paused = !*paused;
                            if *paused { app.memory.push("| SYSTEM: PAUSED |".into(), Palette::GOLD_MID).await; }
                            else { app.memory.push("| SYSTEM: RESUMED |".into(), Palette::PHOSPHOR).await; }
                        }
                        KeyCode::Char('i') => {
                            let mut infinite = app.is_infinite_mode.lock().await;
                            *infinite = !*infinite;
                            if *infinite { app.memory.push("| MODE: INFINITE CODING ENABLED |".into(), Palette::BLUE_BRIGHT).await; }
                            else { app.memory.push("| MODE: INFINITE DISABLED |".into(), Palette::GOLD_MID).await; }
                        }
                        KeyCode::Char('t') => { app.show_todo = !app.show_todo; }
                        KeyCode::Char('a') => { app.auto_accept = !app.auto_accept; }
                        KeyCode::Tab => app.active_pane = (app.active_pane + 1) % 5,
                        KeyCode::Enter => {
                            let objective = app.input.drain(..).collect::<String>();
                            if !objective.is_empty() {
                                if objective == SECRET_KEY {
                                    let _ = app.authenticate(&objective);
                                    app.memory.push("| AUTH: ACCESS GRANTED [PREMIUM] |".into(), Palette::PHOSPHOR).await;
                                } else if objective.starts_with("/api ") {
                                    let parts: Vec<&str> = objective[5..].splitn(3, ' ').collect();
                                    if parts.len() >= 3 {
                                        if let Err(e) = app.db.store_api_key(&parts[0], &parts[1], &parts[2]) {
                                            log_error(&format!("Failed: {}", e));
                                        } else { app.memory.push("| API: KEY STORED |".into(), Palette::SUCCESS).await; }
                                    }
                                } else if objective.starts_with("/mcp ") {
                                    app.mcp_config = objective[5..].to_string();
                                    app.memory.push("| MCP: CONFIGURED |".into(), Palette::SUCCESS).await;
                                } else {
                                    log_info(&format!("INPUT: {}", objective));
                                    let executor = app.executor.clone();
                                    let busy_flag = app.is_busy.clone();
                                    tokio::spawn(async move {
                                        let mut b = busy_flag.lock().await;
                                        *b = true;
                                        let _ = executor.execute_task(&objective).await;
                                        let mut b = busy_flag.lock().await;
                                        *b = false;
                                    });
                                }
                            }
                        }
                        KeyCode::Char(c) => app.input.push(c),
                        KeyCode::Backspace => { app.input.pop(); }
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.pulse += 0.08;
            app.refresh_sys();
            *app.request_count.lock().await += 1;
            last_tick = Instant::now();
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    log_info("RAZIEL shutting down");
    Ok(())
}

fn truncate_text(text: &str, max_width: usize) -> String {
    let mut result = String::new();
    for c in text.chars() {
        if result.len() + 1 > max_width { break; }
        result.push(c);
    }
    if result.len() < text.len() { result.push_str("..."); }
    result
}

// Skeuomorphic console styling helpers
fn console_border(title: &str) -> String {
    format!("+-- {} --+", title)
}

fn inner_shadow() -> Color {
    Color::Rgb(5, 5, 8)
}

fn metal_surface() -> Color {
    Color::Rgb(25, 28, 35)
}

fn label_plate() -> Color {
    Color::Rgb(45, 48, 55)
}

fn led_on() -> Color {
    Color::Rgb(0, 255, 150)
}

fn led_off() -> Color {
    Color::Rgb(60, 65, 75)
}

fn copper_accent() -> Color {
    Color::Rgb(180, 110, 50)
}

fn ui(f: &mut Frame, app: &mut App, logs: &Vec<(String, Color)>, is_busy: bool, _is_paused: bool) {
    let size = f.area();
    let width = size.width as usize;
    let height = size.height as usize;
    
    if width < 50 || height < 18 {
        let small_msg = Paragraph::new("TERMINAL TOO SMALL - RESIZE");
        f.render_widget(small_msg, size);
        return;
    }
    
    // Phi-based layout
    let header_h: u16 = 6;
    let status_h: u16 = 3;
    let main_h: u16 = height.saturating_sub(9) as u16;
    
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(header_h),
            Constraint::Min(main_h),
            Constraint::Length(status_h),
        ].as_ref())
        .split(size);

    // ============================================================================
    // TACTICAL HEADER - Brushed metal with hardware details
    // ============================================================================
    let pulse = app.pulse;
    let pulse_slow = (pulse * 0.3).sin();
    let pulse_fast = (pulse * 1.5).sin();
    
    let is_auth = app.user_session.blocking_lock().is_some();
    let uptime = app.start_time.elapsed().as_secs();

    // Pillar 1: Environmental Materiality (Brushed Gunmetal simulation via shifting BG)
    let metal_bg = if (pulse * 0.1).sin() > 0.0 { Palette::GUNMETAL } else { Color::Rgb(20, 22, 28) };
    
    // Status LEDs
    let sync_led = if is_busy { led_on() } else { led_off() };
    let mode_led = if *app.is_infinite_mode.blocking_lock() { Color::Rgb(255, 180, 0) } else { led_off() };
    let auth_led = if is_auth { led_on() } else { Color::Rgb(255, 50, 50) };
    
    let header_text = Text::from(vec![
        Line::from(vec![Span::raw("+=============================================================================+")]),
        Line::from(vec![
            Span::styled("| ", Style::default().fg(copper_accent())),
            Span::styled("* RAZIEL TACTICAL CONSOLE v15.0 ", Style::default().fg(Color::Rgb(255,255,255)).add_modifier(Modifier::BOLD)),
            Span::styled("[TACTICAL] ", Style::default().fg(Color::Rgb(100, 120, 140))),
            Span::styled("| ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("SYNC ", Style::default().fg(Color::Rgb(100,110,120))),
            Span::styled("*", Style::default().fg(sync_led).add_modifier(Modifier::BOLD)),
            Span::styled(" ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("MODE ", Style::default().fg(Color::Rgb(100,110,120))),
            Span::styled(if *app.is_infinite_mode.blocking_lock() { "*" } else { "o" }, Style::default().fg(mode_led).add_modifier(Modifier::BOLD)),
            Span::styled(" ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("AUTH ", Style::default().fg(Color::Rgb(100,110,120))),
            Span::styled("*", Style::default().fg(auth_led).add_modifier(Modifier::BOLD)),
            Span::styled("  | ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("CPU ", Style::default().fg(Color::Rgb(100,110,120))),
            Span::styled(format!("{:>3.0}%", app.cpu_usage), Style::default().fg(if app.cpu_usage > 80.0 { Color::Rgb(255,50,50) } else { Color::Rgb(150,200,255) }).add_modifier(Modifier::BOLD)),
            Span::styled("  ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("MEM ", Style::default().fg(Color::Rgb(100,110,120))),
            Span::styled(format!("{:>3.0}%", app.mem_usage), Style::default().fg(Color::Rgb(150,180,220)).add_modifier(Modifier::BOLD)),
            Span::styled("  ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("TIME ", Style::default().fg(Color::Rgb(100,110,120))),
            Span::styled(format!("{:02}:{:02}:{:02}", uptime/3600, (uptime%3600)/60, uptime%60), Style::default().fg(Color::Rgb(200,210,220))),
            Span::styled(" |", Style::default().fg(copper_accent())),
        ]),
        Line::from(vec![Span::raw("+=============================================================================+")]),
        Line::from(vec![
            Span::styled("| CONTROLS: ", Style::default().fg(Color::Rgb(80,90,100))),
            Span::styled("[P]ause ", Style::default().fg(Color::Rgb(120,150,200))),
            Span::styled("[I]nfinite ", Style::default().fg(Color::Rgb(120,150,200))),
            Span::styled("[T]odo ", Style::default().fg(Color::Rgb(120,150,200))),
            Span::styled("[A]uto ", Style::default().fg(Color::Rgb(120,150,200))),
            Span::styled("[Q]uit ", Style::default().fg(Color::Rgb(120,150,200))),
            Span::styled("[2xCtrl+C]logout ", Style::default().fg(Color::Rgb(255,80,80))),
            Span::styled("                                           ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("|", Style::default().fg(copper_accent())),
        ]),
        Line::from(vec![
            Span::styled("| HARDWARE: ", Style::default().fg(Color::Rgb(80,90,100))),
            Span::styled("HEX-BOLT-1 ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("HEX-BOLT-2 ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("CHASSIS-MKII ", Style::default().fg(Color::Rgb(70,75,85))),
            Span::styled("PHI-GRID ", Style::default().fg(Color::Rgb(180,140,50))),
            Span::styled(format!("{:.3}", PHI), Style::default().fg(copper_accent()).add_modifier(Modifier::BOLD)),
            Span::styled("                                          ", Style::default().fg(Color::Rgb(60,65,70))),
            Span::styled("|", Style::default().fg(copper_accent())),
        ]),
        Line::from(vec![Span::raw("+=============================================================================+")]),
    ]);

    let header_block = Block::default()
        .style(Style::default().bg(metal_bg));
    f.render_widget(Paragraph::new(header_text).block(header_block), main_chunks[0]);

    // Pillar 4: Hardware Affordances - Hex Bolts [⬢]
    let bolt = Span::styled(" [⬢] ", Style::default().fg(Palette::GRAPHITE));
    let hardware_frame = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Palette::GRAPHITE))
        .title_top(bolt.clone())
        .title_bottom(bolt.clone());
    f.render_widget(hardware_frame, size);

    // ============================================================================
    // MAIN PANEL - Phi split (38.2% / 61.8%)
    // ============================================================================
    let phi_split = ((width as f64) / PHI) as usize;
    let left_w = width.saturating_sub(phi_split).max(25).max(20).min(40);
    let right_w = width.saturating_sub(left_w);
    
    let deck_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(left_w as u16),
            Constraint::Length(right_w as u16),
        ].as_ref())
        .split(main_chunks[1]);

    // ============================================================================
    // LEFT PANEL - Primary Monolith (Hardware Console)
    // ============================================================================
    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(14),
            Constraint::Length(10),
            Constraint::Min(6),
        ].as_ref())
        .split(deck_chunks[0]);

    // Neural Core Display
    let orb_frame = ((pulse * 2.0) as usize) % 4;
    let orb_chars = ["[O]", "[o]", "[+]", "[o]"];
    let orb = orb_chars[orb_frame];
    
    let orb_block = Block::default()
        .title(console_border("NEURAL CORE"))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(copper_accent()))
        .style(Style::default().bg(inner_shadow())); // Pillar 3: Recessed Matrix
    
    let core_text = vec![
        Line::from(""),
        Line::from(vec![Span::styled("       .---.", Style::default().fg(Color::Rgb(50,55,65)))]),
        Line::from(vec![Span::styled("      /     \\", Style::default().fg(Color::Rgb(50,55,65)))]),
        Line::from(vec![Span::styled(format!("     |  {}  |", orb), Style::default().fg(if is_busy { led_on() } else { Color::Rgb(80,90,100) }).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled("      \\     /", Style::default().fg(Color::Rgb(50,55,65)))]),
        Line::from(vec![Span::styled("       '---'", Style::default().fg(Color::Rgb(50,55,65)))]),
        Line::from(""),
        Line::from(vec![Span::styled("  STATUS: ", Style::default().fg(Color::Rgb(100,110,120)))]),
        Line::from(vec![Span::styled(if is_busy { "[*] ACTIVE  " } else { "[ ] STANDBY" }, Style::default().fg(if is_busy { led_on() } else { Color::Rgb(80,90,100) }).add_modifier(Modifier::BOLD))]),
        Line::from(""),
        Line::from(vec![Span::styled("  GRID: ", Style::default().fg(Color::Rgb(100,110,120)))]),
        Line::from(vec![Span::styled(format!("  PHI: {:.4}", PHI), Style::default().fg(copper_accent()))]),
    ];
    f.render_widget(Paragraph::new(core_text).block(orb_block).alignment(Alignment::Center), left_chunks[0]);

    // Telemetry Deck
    let metrics_block = Block::default()
        .title(console_border("TELEMETRY"))
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Rgb(80,90,100)))
        .style(Style::default().bg(inner_shadow())); // Pillar 3: Recessed Matrix
    
    let cpu_bar_len = (app.cpu_usage as usize / 10).min(10);
    let mem_bar_len = (app.mem_usage as usize / 10).min(10);
    let cpu_bar = "█".repeat(cpu_bar_len);
    let cpu_empty = "░".repeat(10 - cpu_bar_len);
    let mem_bar = "█".repeat(mem_bar_len);
    let mem_empty = "░".repeat(10 - mem_bar_len);
    
    let metrics_text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(" CPU: [", Style::default().fg(Color::Rgb(100,110,120))),
            Span::styled(&cpu_bar, Style::default().fg(if app.cpu_usage > 80.0 { Color::Rgb(255,80,80) } else { led_on() })),
            Span::styled(&cpu_empty, Style::default().fg(Color::Rgb(50,55,60))),
            Span::styled(format!("] {:>3.0}%", app.cpu_usage), Style::default().fg(Color::Rgb(200,210,220))),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(" MEM: [", Style::default().fg(Color::Rgb(100,110,120))),
            Span::styled(&mem_bar, Style::default().fg(Color::Rgb(100,180,255))),
            Span::styled(&mem_empty, Style::default().fg(Color::Rgb(50,55,60))),
            Span::styled(format!("] {:>3.0}%", app.mem_usage), Style::default().fg(Color::Rgb(200,210,220))),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(" TOKENS: ", Style::default().fg(Color::Rgb(100,110,120)))]),
        Line::from(vec![Span::styled(format!(" {}", (pulse * 1000.0) as u64), Style::default().fg(copper_accent()))]),
        Line::from(vec![Span::styled(" RPM: ", Style::default().fg(Color::Rgb(100,110,120)))]),
        Line::from(vec![Span::styled(format!("{}/60", *app.request_count.blocking_lock()), Style::default().fg(copper_accent()))]),
        Line::from(vec![Span::styled(" CRED: ", Style::default().fg(Color::Rgb(100,110,120)))]),
        Line::from(vec![Span::styled(format!("${:.2}", *app.credits.blocking_lock()), Style::default().fg(if *app.credits.blocking_lock() > 0.0 { led_on() } else { Color::Rgb(255,80,80) }))]),
    ];
    f.render_widget(Paragraph::new(metrics_text).block(metrics_block), left_chunks[1]);

    // Agent Array
    let agents_block = Block::default()
        .title(console_border("AGENT ARRAY"))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(60,65,75)))
        .style(Style::default().bg(inner_shadow())); // Pillar 3: Recessed Matrix
    
    let agents_list = vec![
        Line::from(vec![Span::styled(" [>], ARCHITECT ", Style::default().fg(Color::Rgb(255,0,255)))]),
        Line::from(vec![Span::styled(if is_busy { "   * ACTIVE" } else { "   - IDLE" }, Style::default().fg(if is_busy { Color::Rgb(255,0,255) } else { Color::Rgb(70,75,85) }))]),
        Line::from(vec![Span::styled(" [>], ALCHEMY ", Style::default().fg(Color::Rgb(130,255,0)))]),
        Line::from(vec![Span::styled(if is_busy { "   * ACTIVE" } else { "   - IDLE" }, Style::default().fg(if is_busy { Color::Rgb(130,255,0) } else { Color::Rgb(70,75,85) }))]),
        Line::from(vec![Span::styled(" [>], SERAPHIM ", Style::default().fg(Color::Rgb(255,80,0)))]),
        Line::from(vec![Span::styled(if is_busy { "   * ACTIVE" } else { "   - IDLE" }, Style::default().fg(if is_busy { Color::Rgb(255,80,0) } else { Color::Rgb(70,75,85) }))]),
        Line::from(vec![Span::styled(" [>], QA_CORE ", Style::default().fg(Color::Rgb(0,100,255)))]),
        Line::from(vec![Span::styled(if is_busy { "   * ACTIVE" } else { "   - IDLE" }, Style::default().fg(if is_busy { Color::Rgb(0,100,255) } else { Color::Rgb(70,75,85) }))]),
    ];
    f.render_widget(Paragraph::new(agents_list).block(agents_block), left_chunks[2]);

    // ============================================================================
    // RIGHT PANEL - Auxiliary Array (Log Stream)
    // ============================================================================
    let log_block = Block::default()
        .title("+-- COGNITIVE STREAM --+")
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::default().fg(if is_busy { copper_accent() } else { Color::Rgb(80,90,100) }))
        .style(Style::default().bg(inner_shadow()));

    let max_log_width = right_w.saturating_sub(4);
    let mut log_items = Vec::new();
    for (msg, color) in logs.iter().rev().take(30) {
        let truncated = truncate_text(msg, max_log_width).to_string();
        let icon = match color {
            c if *c == Palette::PHOSPHOR => "*",
            c if *c == Palette::CRIMSON => "!",
            c if *c == Palette::GOLD_MID => ">",
            c if *c == Palette::GOLD_BRIGHT => ">",
            c if *c == Palette::BLUE_BRIGHT => "-",
            c if *c == Palette::SUCCESS => "+",
            _ => "-",
        };
        log_items.push(ListItem::new(Line::from(vec![
            Span::styled(icon, Style::default().fg(*color).add_modifier(Modifier::BOLD)),
            Span::styled(" ", Style::default().fg(Color::Rgb(80,85,90))),
            Span::styled(truncated, Style::default().fg(Color::Rgb(200,210,220))),
        ])));
    }
    f.render_widget(List::new(log_items).block(log_block), deck_chunks[1]);

    // ============================================================================
    // BOTTOM STATUS - Command Input Shield
    // ============================================================================
    let input_display = truncate_text(&app.input, width.saturating_sub(15)).to_string();
    let cursor = if (pulse * 4.0).sin() > 0.0 { "_" } else { " " };
    
    let status_text = Text::from(vec![
        Line::from(vec![Span::raw("+=============================================================================+")]),
        Line::from(vec![
            Span::styled("| > ", Style::default().fg(led_on()).add_modifier(Modifier::BOLD)),
            Span::styled(&input_display, Style::default().fg(Color::Rgb(200,210,220))),
            Span::styled(cursor, Style::default().fg(copper_accent())),
            Span::raw("                                                                              "),
            Span::raw("|"),
        ]),
        Line::from(vec![Span::raw("+=============================================================================+")]),
    ]);
    
    let status_block = Block::default()
        .borders(Borders::NONE)
        .style(Style::default().bg(metal_bg));
    f.render_widget(Paragraph::new(status_text).block(status_block), main_chunks[2]);
}