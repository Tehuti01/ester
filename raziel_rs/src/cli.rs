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
    widgets::{Block, Borders, Paragraph, BorderType, List, ListItem, Sparkline, Gauge},
    layout::{Layout, Constraint, Direction, Alignment},
    style::{Style, Modifier, Color},
    Terminal,
    Frame,
    text::{Line, Span},
};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use tokio::sync::Mutex;
use auth::{AuthManager, UserSession};
use token_tracker::{TokenTracker, TaskTokenUsage};
use db::RazielDB;
use notification::NotificationManager;

const PHI: f64 = 1.618033988749895;
const SECRET_KEY: &str = "7531";

fn log_error(msg: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("raziel_errors.log")
    {
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(file, "[{}] ERROR: {}", timestamp, msg);
    }
}

fn log_info(msg: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("raziel.log")
    {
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

        let executor_arc = Arc::new(executor);

        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );
        sys.refresh_all();

        Self {
            memory,
            pulse: 0.0,
            input: String::new(),
            active_pane: 0,
            executor: executor_arc,
            scheduler,
            sys,
            cpu_usage: 0.0,
            mem_usage: 0.0,
            cpu_history: vec![0; 100],
            mem_history: vec![0; 100],
            is_busy: Arc::new(Mutex::new(false)),
            start_time: Instant::now(),
            auth_manager,
            user_session: Arc::new(Mutex::new(None)),
            token_tracker,
            db,
            notifications,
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
        if self.cpu_history.len() > 100 { self.cpu_history.remove(0); }
        
        self.mem_history.push(self.mem_usage as u64);
        if self.mem_history.len() > 100 { self.mem_history.remove(0); }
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

    async fn check_loop(&self, task: &str) -> bool {
        let mut loop_det = self.loop_detection.lock().await;
        if loop_det.contains(&task.to_string()) {
            return true;
        }
        loop_det.push(task.to_string());
        if loop_det.len() > 10 {
            loop_det.remove(0);
        }
        false
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    setup_panic_handler();
    log_info("RAZIEL starting up...");
    
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() > 1 {
        println!("Use 'raziel' for interactive mode or 'raziel-cli <task>' for CLI");
        return Ok(());
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    
    app.executor.ignite_swarm().await;
    
    app.memory.push("❖ RAZIEL v15.0 [PREMIUM]".into(), Palette::BLUE_BRIGHT).await;
    app.memory.push("Enter /login or paste secret key (7531)".into(), Palette::GOLD_MID).await;
    app.memory.push("COGNITIVE RADIUS STABLE. AWAITING DIRECTIVES.".into(), Palette::PHOSPHOR).await;
    
    log_info("Terminal UI initialized");

    let tick_rate = Duration::from_millis(32);
    let mut last_tick = Instant::now();
    let mut ctrl_c_count = 0;

    loop {
        let logs_copy = {
            let l = app.memory.logs.lock().await;
            l.clone()
        };
        let is_busy = {
            let b = app.is_busy.lock().await;
            *b
        };
        let is_paused = {
            let p = app.is_paused.lock().await;
            *p
        };
        
        terminal.draw(|f| ui(f, &mut app, &logs_copy, is_busy, is_paused))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('c') if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => {
                            ctrl_c_count += 1;
                            if ctrl_c_count >= 2 {
                                log_info("User pressed Ctrl+C twice - logging out");
                                *app.user_session.lock().await = None;
                                app.memory.push("Logged out. Session terminated.".into(), Palette::CRIMSON).await;
                                ctrl_c_count = 0;
                            }
                        }
                        KeyCode::Char('q') => break,
                        KeyCode::Char('p') => {
                            let mut paused = app.is_paused.lock().await;
                            *paused = !*paused;
                            if *paused {
                                app.memory.push("⏸ PAUSED".into(), Palette::GOLD_MID).await;
                            } else {
                                app.memory.push("▶ RESUMED".into(), Palette::PHOSPHOR).await;
                            }
                        }
                        KeyCode::Char('i') => {
                            let mut infinite = app.is_infinite_mode.lock().await;
                            *infinite = !*infinite;
                            if *infinite {
                                app.memory.push("∞ INFINITE CODE MODE ENABLED".into(), Palette::BLUE_BRIGHT).await;
                            } else {
                                app.memory.push("∞ INFINITE MODE DISABLED".into(), Palette::GOLD_MID).await;
                            }
                        }
                        KeyCode::Char('t') => {
                            app.show_todo = !app.show_todo;
                        }
                        KeyCode::Char('a') => {
                            app.auto_accept = !app.auto_accept;
                        }
                        KeyCode::Tab => app.active_pane = (app.active_pane + 1) % 5,
                        KeyCode::Enter => {
                            let objective = app.input.drain(..).collect::<String>();
                            if !objective.is_empty() {
                                if objective.starts_with("/login") {
                                    app.memory.push("Enter secret key (7531) or wait for Google auth...".into(), Palette::GOLD_MID).await;
                                } else if objective == SECRET_KEY {
                                    let _ = app.authenticate(&objective);
                                    app.memory.push("✓ AUTHENTICATED - Premium Access".into(), Palette::PHOSPHOR).await;
                                } else if objective.starts_with("/mcp ") {
                                    app.mcp_config = objective[5..].to_string();
                                    app.memory.push("MCP configured".into(), Palette::SUCCESS).await;
                                } else if objective.starts_with("/api ") {
                                    let parts: Vec<&str> = objective[5..].splitn(3, ' ').collect();
                                    if parts.len() >= 3 {
                                        if let Err(e) = app.db.store_api_key(&parts[0], &parts[1], &parts[2]) {
                                            log_error(&format!("Failed to store API key: {}", e));
                                        } else {
                                            app.memory.push("API key stored securely".into(), Palette::SUCCESS).await;
                                        }
                                    }
                                } else {
                                    log_info(&format!("User input: {}", objective));
                                    
                                    if app.check_loop(&objective).await {
                                        app.memory.push("⚠ LOOP DETECTED - Stopping repeated task".into(), Palette::CRIMSON).await;
                                        continue;
                                    }
                                    
                                    if objective.to_lowercase().contains("todo") || objective.len() > 100 {
                                        app.todo_items.push((objective.clone(), false));
                                        app.memory.push("📋 Task added to TODO".into(), Palette::GOLD_MID).await;
                                    }

                                    let executor = app.executor.clone();
                                    let busy_flag = app.is_busy.clone();
                                    let tokens = app.current_task_tokens.clone();
                                    let tracker = app.token_tracker.clone();
                                    let session = app.user_session.clone();
                                    let db = app.db.clone();
                                    
                                    tokio::spawn(async move {
                                        {
                                            let mut b = busy_flag.lock().await;
                                            *b = true;
                                        }
                                        
                                        let task_start = Instant::now();
                                        let result = executor.execute_task(&objective).await;
                                        let duration = task_start.elapsed();
                                        
                                        {
                                            let mut t = tokens.lock().await;
                                            t.total_tokens = (duration.as_secs() * 100) as u64;
                                            t.duration_ms = duration.as_millis() as u64;
                                        }
                                        
                                        if let Some(s) = session.lock().await.as_ref() {
                                            let _ = tracker.record_task(&objective, &s.user_id, duration).await;
                                        }
                                        
                                        if let Err(e) = result {
                                            log_error(&format!("Task failed: {}", e));
                                            let _ = db.record_error(&objective, &e.to_string());
                                        }
                                        
                                        {
                                            let mut b = busy_flag.lock().await;
                                            *b = false;
                                        }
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
            app.pulse += 0.05;
            app.refresh_sys();
            
            let mut count = app.request_count.lock().await;
            *count += 1;
            if *count >= 60 {
                *count = 0;
            }
            
            last_tick = Instant::now();
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    log_info("RAZIEL shutting down");
    Ok(())
}

fn ui(f: &mut Frame, app: &mut App, logs: &Vec<(String, Color)>, is_busy: bool, is_paused: bool) {
    let size = f.area();
    let height = size.height as f64;
    let width = size.width as f64;
    
    let phi_h1 = (height / PHI).round() as u16;
    let phi_h2 = (height / PHI / PHI).round() as u16;
    let phi_h3 = height as u16 - phi_h1 - phi_h2;
    
    let phi_w1 = (width / PHI).round() as u16;
    let phi_w2 = (width - phi_w1 as f64).round() as u16;

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(phi_h1),
            Constraint::Length(3),
        ].as_ref())
        .split(size);

    // === HEADER ===
    let pulse_val = (app.pulse.sin() + 1.0) / 2.0;
    let header_color = Color::Rgb(
        (10.0 + 60.0 * pulse_val) as u8,
        (25.0 + 105.0 * pulse_val) as u8,
        (80.0 + 175.0 * pulse_val) as u8,
    );

    let session = app.user_session.blocking_lock();
    let is_authenticated = session.is_some();
    let user_info = if let Some(s) = session.as_ref() {
        format!("{} | {}", s.name, if s.is_premium { "⭐ PREMIUM" } else { "FREE" })
    } else {
        "Not authenticated".to_string()
    };
    drop(session);

    let uptime = app.start_time.elapsed().as_secs();
    let header_text = Line::from(vec![
        Span::styled("❖ RAZIEL ", Style::default().fg(Palette::GOLD_MID).add_modifier(Modifier::BOLD)),
        Span::styled("[v15.0] ", Style::default().fg(Palette::BLUE_MID)),
        Span::styled("│ ", Style::default().fg(Palette::GREY_SOFT)),
        Span::styled(&user_info, Style::default().fg(if is_authenticated { Palette::PHOSPHOR } else { Palette::GREY_SOFT })),
        Span::styled(" │ ", Style::default().fg(Palette::GREY_SOFT)),
        Span::styled(format!("CPU:{:>2.0}% ", app.cpu_usage), Style::default().fg(if app.cpu_usage > 80.0 { Palette::CRIMSON } else { Palette::BLUE_BRIGHT })),
        Span::styled(format!("MEM:{:>2.0}% ", app.mem_usage), Style::default().fg(Palette::BLUE_MID)),
        Span::styled("│ ", Style::default().fg(Palette::GREY_SOFT)),
        Span::styled(format!("{:02}:{:02}:{:02}", uptime / 3600, (uptime % 3600) / 60, uptime % 60), Style::default().fg(Palette::WHITE)),
    ]);

    let header_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::default().fg(header_color))
        .title(Span::styled(" DIVINE TERMINAL ", Style::default().fg(Palette::GOLD_MID).add_modifier(Modifier::BOLD)));
    
    f.render_widget(Paragraph::new(header_text).block(header_block).alignment(Alignment::Center), main_chunks[0]);

    // === MAIN CONTENT ===
    let deck_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Percentage(70),
        ].as_ref())
        .split(main_chunks[1]);

    // LEFT PANEL
    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(14),
            Constraint::Length(10),
            Constraint::Min(5),
        ].as_ref())
        .split(deck_chunks[0]);

    // Neural Orb / Auth Status
    let orb_state = if is_paused { " ⏸ " } else if *app.is_infinite_mode.blocking_lock() { " ∞ " } else { " ● " };
    let orb_color = if is_paused { Palette::GOLD_MID } else if is_busy { Palette::BLUE_BRIGHT } else { Palette::PHOSPHOR };
    
    let auth_block = Block::default()
        .title(" NEURAL ORB ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Palette::GOLD_MID));
    
    let auth_content = vec![
        Line::from(Span::styled(format!("   ( ( {} ) )   ", orb_state), Style::default().fg(orb_color).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(Span::styled(" MODE: ", Style::default().fg(Palette::GREY_SOFT))),
        Line::from(Span::styled(if is_paused { " ⏸ PAUSED" } else if *app.is_infinite_mode.blocking_lock() { " ∞ INFINITE" } else { " ● ACTIVE" }, Style::default().fg(orb_color))),
        Line::from(""),
        Line::from(Span::styled(" FLAGS: ", Style::default().fg(Palette::GREY_SOFT))),
        Line::from(Span::styled(format!(" {} Auto-accept", if app.auto_accept { "✓" } else { "✗" }), Style::default().fg(if app.auto_accept { Palette::PHOSPHOR } else { Palette::GREY_SOFT }))),
    ];
    f.render_widget(Paragraph::new(auth_content).block(auth_block).alignment(Alignment::Center), left_chunks[0]);

    // Token Usage
    let tokens = app.current_task_tokens.blocking_lock();
    let token_block = Block::default()
        .title(" TOKEN USAGE ")
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Palette::BLUE_BRIGHT));
    
    let token_data = vec![
        Line::from(Span::styled(format!(" Current: {} tokens", tokens.total_tokens), Style::default().fg(Palette::WHITE))),
        Line::from(Span::styled(format!(" Duration: {}ms", tokens.duration_ms), Style::default().fg(Palette::GREY_LIGHT))),
        Line::from(Span::styled(format!(" RPM: {}/60", *app.request_count.blocking_lock()), Style::default().fg(Palette::GOLD_MID))),
        Line::from(""),
        Line::from(Span::styled(format!(" Credits: ${:.2}", *app.credits.blocking_lock()), Style::default().fg(if *app.credits.blocking_lock() > 0.0 { Palette::PHOSPHOR } else { Palette::CRIMSON }))),
    ];
    f.render_widget(Paragraph::new(token_data).block(token_block), left_chunks[1]);

    // Context / Todo
    let ctx_block = Block::default()
        .title(if app.show_todo { " TODO LIST " } else { " CONTEXT " })
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Palette::GREY_SOFT));
    
    let mut ctx_items = vec![];
    if app.show_todo {
        for (i, (task, done)) in app.todo_items.iter().enumerate() {
            ctx_items.push(ListItem::new(Line::from(vec![
                Span::styled(if *done { "✓" } else { "○" }, Style::default().fg(if *done { Palette::PHOSPHOR } else { Palette::GOLD_MID })),
                Span::styled(format!(" {}", task), Style::default().fg(Palette::WHITE)),
            ])));
        }
    } else {
        for (i, ctx) in app.context_window.iter().take(10).enumerate() {
            ctx_items.push(ListItem::new(Line::from(vec![
                Span::styled(format!("{:>2}. ", i + 1), Style::default().fg(Palette::GREY_SOFT)),
                Span::styled(ctx, Style::default().fg(Palette::WHITE)),
            ])));
        }
    }
    f.render_widget(List::new(ctx_items).block(ctx_block), left_chunks[2]);

    // RIGHT PANEL - Logs
    let log_block = Block::default()
        .title(" COGNITIVE FEED ")
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::default().fg(if is_busy { Palette::GOLD_MID } else { Palette::BLUE_BRIGHT }));

    let mut log_items = vec![];
    for (msg, color) in logs.iter().rev().take(50) {
        log_items.push(ListItem::new(Line::from(vec![
            Span::styled("◈ ", Style::default().fg(*color)),
            Span::styled(msg, Style::default().fg(Palette::WHITE)),
        ])));
    }

    f.render_widget(List::new(log_items).block(log_block), deck_chunks[1]);

    // === INPUT ===
    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(if is_paused { Palette::GOLD_MID } else { Palette::BLUE_BRIGHT }))
        .title(Span::styled(" COMMAND INPUT ", Style::default().fg(Palette::GOLD_MID).add_modifier(Modifier::BOLD)));
    
    let cursor = if (app.pulse * 4.0).sin() > 0.0 { "▌" } else { " " };
    let input_prefix = if is_paused { "⏸ PAUSED" } else if *app.is_infinite_mode.blocking_lock() { "∞ CODE" } else { "RAZIEL" };
    
    let input_text = Line::from(vec![
        Span::styled(format!(" [{}]:~$ ", input_prefix), Style::default().fg(Palette::BLUE_BRIGHT).add_modifier(Modifier::BOLD)),
        Span::styled(&app.input, Style::default().fg(Palette::WHITE)),
        Span::styled(cursor, Style::default().fg(Palette::GOLD_MID)),
    ]);

    f.render_widget(Paragraph::new(input_text).block(input_block), main_chunks[2]);
}