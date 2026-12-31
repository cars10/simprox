use clap::{Arg, ArgAction, ArgMatches, Command};

#[derive(Debug, Clone)]
pub struct HeaderRule {
    pub name: String,
    pub value: Option<String>, // None means remove the header
}

fn parse_header_rule(s: &str) -> HeaderRule {
    if let Some((name, value)) = s.split_once(':') {
        let value = if value.trim().is_empty() { None } else { Some(value.trim().to_string()) };
        HeaderRule {
            name: name.trim().to_string(),
            value,
        }
    } else {
        // No colon provided: treat as a directive to remove the header
        HeaderRule {
            name: s.trim().to_string(),
            value: None,
        }
    }
}

#[derive(Debug)]
pub struct Config {
    pub listen: String,
    pub target_host: String,
    pub skip_ssl_verify: bool,
    pub skip_cors: bool,
    pub req_headers: Vec<HeaderRule>,
    pub resp_headers: Vec<HeaderRule>,
    pub strip_prefix: Option<String>,
    pub debug_headers: bool,
    pub no_via: bool,
}

impl Config {
    pub fn build() -> Self {
        let matches = cli_args();
        let listen = matches
            .get_one::<String>("listen")
            .expect("invalid listen")
            .to_string();

        let mut target_host = matches
            .get_one::<String>("target_host")
            .expect("invalid target")
            .trim_end_matches('/')
            .to_string();
        if !target_host.starts_with("http") {
            target_host = format!("http://{}", target_host)
        }

        let skip_ssl_verify = matches.get_flag("skip-ssl-verify");
        let skip_cors = matches.get_flag("skip-cors");

        let req_headers: Vec<HeaderRule> = matches
            .get_many::<String>("req_header")
            .unwrap_or_default()
            .map(|s| parse_header_rule(s))
            .collect();

        let resp_headers: Vec<HeaderRule> = matches
            .get_many::<String>("resp_header")
            .unwrap_or_default()
            .map(|s| parse_header_rule(s))
            .collect();

        let strip_prefix = matches
            .get_one::<String>("strip_prefix")
            .map(|s| s.trim_end_matches('/').to_string());

        let debug_headers = matches.get_flag("debug_headers");
        let no_via = matches.get_flag("no_via");

        Config {
            listen,
            target_host,
            skip_ssl_verify,
            skip_cors,
            req_headers,
            resp_headers,
            strip_prefix,
            debug_headers,
            no_via,
        }
    }
}

fn cli_args() -> ArgMatches {
    Command::new("simprox")
        .version(crate_version!())
        .about("Simple proxy server")
        .arg(
            Arg::new("listen")
                .env_os("LISTEN")
                .long("listen")
                .short('l')
                .value_name("host:port")
                .default_value("127.0.0.1:7000")
                .help("Set the host for the proxy server itself"),
        )
        .arg(
            Arg::new("target_host")
                .env_os("TARGET_HOST")
                .long("target-host")
                .short('t')
                .value_name("[http(s)://]host:port")
                .required(true)
                .help("Sets the proxy target (required)"),
        )
        .arg(
            Arg::new("skip-ssl-verify")
                .env_os("SKIP_SSL_VERIFY")
                .long("skip-ssl-verify")
                .action(ArgAction::SetTrue)
                .help("Disable ssl certificate verification"),
        )
        .arg(
            Arg::new("skip-cors")
                .env_os("SKIP_CORS")
                .long("skip-cors")
                .action(ArgAction::SetTrue)
                .help("Ignore target CORS headers and always allow all origins/methods/headers"),
        )
        .arg(
            Arg::new("req_header")
                .long("req-header")
                .short('H')
                .action(ArgAction::Append)
                .value_name("NAME:VALUE")
                .help("Add or override a request header. Use 'NAME:' or just 'NAME' to remove it."),
        )
        .arg(
            Arg::new("resp_header")
                .long("resp-header")
                .action(ArgAction::Append)
                .value_name("NAME:VALUE")
                .help("Add or override a response header. Use 'NAME:' or just 'NAME' to remove it."),
        )
        .arg(
            Arg::new("strip_prefix")
                .long("strip-prefix")
                .value_name("PATH")
                .help("Strip this prefix from the incoming request path before forwarding"),
        )
        .arg(
            Arg::new("debug_headers")
                .env_os("DEBUG_HEADERS")
                .long("debug-headers")
                .action(ArgAction::SetTrue)
                .help("Display request and response headers in logs"),
        )
        .arg(
            Arg::new("no_via")
                .env_os("NO_VIA")
                .long("no-via")
                .action(ArgAction::SetTrue)
                .help("Suppress adding the 'Via' header to forwarded requests"),
        )
        .get_matches()
}