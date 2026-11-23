//! Reads the crabgate.conf file into plain data.
use std::path::PathBuf;
use std::time::Duration;

// ANCHOR: types
/// Where a matching request should go.
#[derive(Debug, PartialEq)]
pub enum Target {
    /// Serve files from this folder.
    Static(PathBuf),
    /// Pass the request on to one of these servers.
    Proxy(Vec<String>),
}

#[derive(Debug, PartialEq)]
pub struct Route {
    pub prefix: String,
    pub target: Target,
}

#[derive(Debug, PartialEq)]
pub struct Config {
    pub listen: String,
    pub workers: usize,
    pub cache_bytes: usize,
    pub timeout: Duration,
    pub routes: Vec<Route>,
}
// ANCHOR_END: types

// ANCHOR: parse
impl Config {
    /// Parses the text of a config file. Errors name the line number.
    pub fn parse(text: &str) -> Result<Config, String> {
        let mut config = Config {
            listen: "127.0.0.1:8080".to_string(),
            workers: 8,
            cache_bytes: 16 * 1024 * 1024,
            timeout: Duration::from_secs(5),
            routes: Vec::new(),
        };
        for (i, line) in text.lines().enumerate() {
            let at = |msg: &str| format!("line {}: {msg}", i + 1);
            // Drop comments and surrounding spaces.
            let line = line.split('#').next().unwrap_or("").trim();
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                [] => {} // blank line
                ["listen", addr] => config.listen = addr.to_string(),
                ["workers", n] => {
                    config.workers =
                        n.parse().ok().filter(|&n| n > 0).ok_or_else(
                            || at("workers needs a number above 0"),
                        )?;
                }
                ["cache_mb", n] => {
                    let mb: usize = n
                        .parse()
                        .map_err(|_| at("cache_mb needs a number"))?;
                    config.cache_bytes = mb * 1024 * 1024;
                }
                ["timeout_secs", n] => {
                    let secs: u64 = n
                        .parse()
                        .map_err(|_| at("timeout_secs needs a number"))?;
                    config.timeout = Duration::from_secs(secs.max(1));
                }
                ["route", prefix, "static", dir] => {
                    config.routes.push(Route {
                        prefix: prefix.to_string(),
                        target: Target::Static(PathBuf::from(dir)),
                    });
                }
                ["route", prefix, "proxy", servers @ ..]
                    if !servers.is_empty() =>
                {
                    let servers =
                        servers.iter().map(|s| s.to_string()).collect();
                    config.routes.push(Route {
                        prefix: prefix.to_string(),
                        target: Target::Proxy(servers),
                    });
                }
                _ => {
                    return Err(at(&format!(
                        "cannot understand: {line}"
                    )));
                }
            }
        }
        if config.routes.is_empty() {
            return Err("the config has no routes".to_string());
        }
        if config.routes.iter().any(|r| !r.prefix.starts_with('/')) {
            return Err(
                "every route prefix must start with /".to_string()
            );
        }
        // Longest prefix first, so /api/users wins over /api and /.
        config
            .routes
            .sort_by_key(|r| std::cmp::Reverse(r.prefix.len()));
        Ok(config)
    }

    /// Finds the route for a path, with its position in the list.
    pub fn route_for(&self, path: &str) -> Option<(usize, &Route)> {
        self.routes
            .iter()
            .enumerate()
            .find(|(_, r)| path.starts_with(&r.prefix))
    }
}
// ANCHOR_END: parse

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "
        # a comment
        listen 127.0.0.1:9000
        workers 4
        cache_mb 2
        route /     static ./public
        route /api  proxy 127.0.0.1:9001 127.0.0.1:9002   # two backends
    ";

    #[test]
    fn reads_every_setting() {
        let c = Config::parse(SAMPLE).unwrap();
        assert_eq!(c.listen, "127.0.0.1:9000");
        assert_eq!(c.workers, 4);
        assert_eq!(c.cache_bytes, 2 * 1024 * 1024);
        assert_eq!(c.routes.len(), 2);
    }

    #[test]
    fn longest_prefix_wins() {
        let c = Config::parse(SAMPLE).unwrap();
        let (_, api) = c.route_for("/api/users").unwrap();
        assert!(matches!(api.target, Target::Proxy(_)));
        let (_, home) = c.route_for("/index.html").unwrap();
        assert!(matches!(home.target, Target::Static(_)));
    }

    #[test]
    fn mistakes_name_their_line() {
        let err = Config::parse("listen x\nworkers zero").unwrap_err();
        assert!(err.starts_with("line 2"), "{err}");
        assert!(Config::parse("route / dance now").is_err());
        assert!(Config::parse("listen 1.2.3.4:5").is_err()); // no routes
    }
}
// ANCHOR_END: tests
