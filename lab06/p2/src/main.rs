use rusqlite::{Connection, params};

struct BookmarkDatabase {
    connection: Connection,
}

impl BookmarkDatabase {
    fn new() -> Result<Self, String> {
        let connection =
            Connection::open("bookmarks.db").map_err(|e| format!("Database error: {e}"))?;
        connection
            .execute(
                "CREATE TABLE IF NOT EXISTS bookmarks (
                                id INTEGER PRIMARY KEY,
                                name TEXT NOT NULL,
                                url TEXT NOT NULL )",
                [],
            )
            .map_err(|e| format!("Error {e} at table creation"))?;
        Ok(Self { connection })
    }

    fn add(&self, name: &str, url: &str) -> Result<(), String> {
        self.connection
            .execute(
                "INSERT INTO bookmarks (name, url) VALUES (?1, ?2)",
                params![name, url],
            )
            .map_err(|e| format!("Insert error: {e}"))?;

        println!("Bookmark {name} added");
        Ok(())
    }

    fn search(&self, name: &str) -> Result<(), String> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT name, url FROM bookmarks
            WHERE instr(lower(name), lower(?1)) > 0",
            )
            .map_err(|e| format!("Error to query : {e}"))?;
        let rows = statement
            .query_map(params![name], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| format!("Search error: {e}"))?;
        let mut found = false;

        println!("Looking for {name}");
        for row in rows {
            let (bookmark_name, url) = row.map_err(|e| format!("Reading error: {e}"))?;

            println!("{bookmark_name} : {url}");
            found = true;
        }
        println!();

        if !found {
            println!("No bookmarks were found.");
        }

        Ok(())
    }

    fn execute(&self, arguments: &[String]) -> Result<(), String> {
        match arguments.first().map(String::as_str) {
            Some("add") => {
                if arguments.len() != 3 {
                    return Err("How it's supposed to be used: bk add <name> <url>".to_string());
                }

                self.add(&arguments[1], &arguments[2])
            }

            Some("search") => {
                if arguments.len() != 2 {
                    return Err("How it's supposed to be used: bk search <name>".to_string());
                }

                self.search(&arguments[1])
            }

            Some(operation) => Err(format!("Unknown operation: {operation}")),

            None => Err("How it's supposed to be used: bk <add|search> ...".to_string()),
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
    }
}

fn run() -> Result<(), String> {
    let database = BookmarkDatabase::new()?;

    let contents = std::fs::read_to_string("commands.txt")
        .map_err(|e| format!("Failed to read commands.txt: {e}"))?;

    for line in contents.lines() {
        let mut parts = line.split_whitespace();

        let Some(command) = parts.next() else {
            continue;
        };

        if command.eq_ignore_ascii_case("stop") {
            break;
        }

        if !command.eq_ignore_ascii_case("bk") {
            eprintln!("The command: {command} does not exist.");
            continue;
        }

        let arguments: Vec<String> = parts.map(String::from).collect();

        if let Err(error) = database.execute(&arguments) {
            eprintln!("{error}");
        }
    }

    Ok(())
}
