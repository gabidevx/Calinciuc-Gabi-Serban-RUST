trait Command {
    fn get_name(&self) -> &str;
    fn exec(&mut self, arguments: &[String]) -> Result<(), String>;
}

struct PingCommand;

impl Command for PingCommand {
    fn get_name(&self) -> &str {
        "ping"
    }
    fn exec(&mut self, _arguments: &[String]) -> Result<(), String> {
        println!("pong!");
        Ok(())
    }
}

struct CountCommand;

impl Command for CountCommand {
    fn get_name(&self) -> &str {
        "count"
    }
    fn exec(&mut self, arguments: &[String]) -> Result<(), String> {
        let c: usize = arguments.len();
        println!("counted {c} args");
        Ok(())
    }
}

struct TimesCommand {
    counter: usize,
}

impl Command for TimesCommand {
    fn get_name(&self) -> &str {
        "times"
    }
    fn exec(&mut self, _arguments: &[String]) -> Result<(), String> {
        self.counter += 1;
        println!("times called {} times", self.counter);
        Ok(())
    }
}

struct EchoCommand;

impl Command for EchoCommand {
    fn get_name(&self) -> &str {
        "echo"
    }

    fn exec(&mut self, arguments: &[String]) -> Result<(), String> {
        println!("{}", arguments.join(" "));
        Ok(())
    }
}

struct Terminal {
    commands: Vec<Box<dyn Command>>,
}

impl Terminal {
    fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }
    fn register(&mut self, command: Box<dyn Command>) {
        self.commands.push(command);
    }
    fn execute(&mut self, name: &str, arguments: &[String]) -> Result<(), String> {
        for command in &mut self.commands {
            if command.get_name().eq_ignore_ascii_case(name) {
                return command.exec(arguments);
            }
        }
        match self.suggest_command(name) {
            Some(suggestion) => Err(format!("Unknown command '{name}'. Try '{suggestion}'?")),
            None => Err(format!("Unknown command '{name}'")),
        }
    }
    fn run(&mut self) -> Result<(), String> {
        let contents = std::fs::read_to_string("commands.txt")
            .map_err(|e| format!("Failed to read commands.txt! Error: {e}"))?;
        for line in contents.lines() {
            let mut parts = line.split_whitespace();

            let Some(command_name) = parts.next() else {
                continue;
            };

            if command_name.eq_ignore_ascii_case("stop") {
                break;
            }

            let arguments: Vec<String> = parts.map(String::from).collect();

            if let Err(error) = self.execute(command_name, &arguments) {
                eprintln!("{error}");
            }
        }

        Ok(())
    }

    fn suggest_command(&self, name: &str) -> Option<&str> {
        let mut best: Option<(&str, usize)> = None;

        for command in &self.commands {
            let candidate = command.get_name();
            let distance = edit_distance(name, candidate);

            if distance <= 2 && best.is_none_or(|(_, best_distance)| distance < best_distance) {
                best = Some((candidate, distance));
            }
        }

        best.map(|(candidate, _)| candidate)
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();

    let mut previous: Vec<usize> = (0..=b.len()).collect();

    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![i + 1];

        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);

            let deletion = previous[j + 1] + 1;
            let insertion = current[j] + 1;
            let substitution = previous[j] + cost;

            current.push(deletion.min(insertion).min(substitution));
        }

        previous = current;
    }

    previous[b.len()]
}

fn main() {
    let mut terminal = Terminal::new();

    terminal.register(Box::new(PingCommand));
    terminal.register(Box::new(CountCommand));
    terminal.register(Box::new(TimesCommand { counter: 0 }));
    terminal.register(Box::new(EchoCommand));

    if let Err(error) = terminal.run() {
        eprintln!("{error}");
    }
}
