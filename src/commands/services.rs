//! `port services` — display a reference table of well-known port assignments.

use crate::cli::GlobalOpts;
use crate::utils::colors::muted;
use crate::utils::table::TableBuilder;
use anyhow::Result;
use colored::Colorize;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ServiceEntry {
    pub port: u16,
    pub name: &'static str,
    pub protocol: &'static str,
    pub description: &'static str,
}

/// Curated list of services relevant to developers.
const SERVICES: &[ServiceEntry] = &[
    ServiceEntry {
        port: 21,
        name: "FTP",
        protocol: "TCP",
        description: "File Transfer Protocol",
    },
    ServiceEntry {
        port: 22,
        name: "SSH",
        protocol: "TCP",
        description: "Secure Shell",
    },
    ServiceEntry {
        port: 23,
        name: "Telnet",
        protocol: "TCP",
        description: "Telnet (unencrypted)",
    },
    ServiceEntry {
        port: 25,
        name: "SMTP",
        protocol: "TCP",
        description: "Email (send)",
    },
    ServiceEntry {
        port: 53,
        name: "DNS",
        protocol: "UDP",
        description: "Domain Name System",
    },
    ServiceEntry {
        port: 80,
        name: "HTTP",
        protocol: "TCP",
        description: "HyperText Transfer Protocol",
    },
    ServiceEntry {
        port: 110,
        name: "POP3",
        protocol: "TCP",
        description: "Email (receive)",
    },
    ServiceEntry {
        port: 143,
        name: "IMAP",
        protocol: "TCP",
        description: "Email (IMAP)",
    },
    ServiceEntry {
        port: 443,
        name: "HTTPS",
        protocol: "TCP",
        description: "HTTP over TLS",
    },
    ServiceEntry {
        port: 465,
        name: "SMTPS",
        protocol: "TCP",
        description: "SMTP over TLS",
    },
    ServiceEntry {
        port: 587,
        name: "SMTP (sub)",
        protocol: "TCP",
        description: "SMTP submission",
    },
    ServiceEntry {
        port: 993,
        name: "IMAPS",
        protocol: "TCP",
        description: "IMAP over TLS",
    },
    ServiceEntry {
        port: 995,
        name: "POP3S",
        protocol: "TCP",
        description: "POP3 over TLS",
    },
    ServiceEntry {
        port: 1433,
        name: "MSSQL",
        protocol: "TCP",
        description: "Microsoft SQL Server",
    },
    ServiceEntry {
        port: 1521,
        name: "Oracle DB",
        protocol: "TCP",
        description: "Oracle Database",
    },
    ServiceEntry {
        port: 2181,
        name: "ZooKeeper",
        protocol: "TCP",
        description: "Apache ZooKeeper",
    },
    ServiceEntry {
        port: 2375,
        name: "Docker",
        protocol: "TCP",
        description: "Docker (unencrypted)",
    },
    ServiceEntry {
        port: 2376,
        name: "Docker TLS",
        protocol: "TCP",
        description: "Docker over TLS",
    },
    ServiceEntry {
        port: 3000,
        name: "Dev server",
        protocol: "TCP",
        description: "Common dev server (Next.js/React/etc)",
    },
    ServiceEntry {
        port: 3306,
        name: "MySQL",
        protocol: "TCP",
        description: "MySQL / MariaDB",
    },
    ServiceEntry {
        port: 4200,
        name: "Angular",
        protocol: "TCP",
        description: "Angular CLI dev server",
    },
    ServiceEntry {
        port: 4443,
        name: "HTTPS alt",
        protocol: "TCP",
        description: "HTTPS alternate",
    },
    ServiceEntry {
        port: 5000,
        name: "Flask",
        protocol: "TCP",
        description: "Python Flask default",
    },
    ServiceEntry {
        port: 5173,
        name: "Vite",
        protocol: "TCP",
        description: "Vite dev server",
    },
    ServiceEntry {
        port: 5432,
        name: "PostgreSQL",
        protocol: "TCP",
        description: "PostgreSQL",
    },
    ServiceEntry {
        port: 5672,
        name: "AMQP",
        protocol: "TCP",
        description: "RabbitMQ AMQP",
    },
    ServiceEntry {
        port: 6379,
        name: "Redis",
        protocol: "TCP",
        description: "Redis",
    },
    ServiceEntry {
        port: 7474,
        name: "Neo4j HTTP",
        protocol: "TCP",
        description: "Neo4j HTTP",
    },
    ServiceEntry {
        port: 8000,
        name: "Dev alt",
        protocol: "TCP",
        description: "Common alternative dev port",
    },
    ServiceEntry {
        port: 8080,
        name: "HTTP alt",
        protocol: "TCP",
        description: "HTTP alternate / Java Tomcat",
    },
    ServiceEntry {
        port: 8443,
        name: "HTTPS alt",
        protocol: "TCP",
        description: "HTTPS alternate",
    },
    ServiceEntry {
        port: 8888,
        name: "Jupyter",
        protocol: "TCP",
        description: "Jupyter Notebook",
    },
    ServiceEntry {
        port: 9000,
        name: "SonarQube",
        protocol: "TCP",
        description: "SonarQube / PHP-FPM",
    },
    ServiceEntry {
        port: 9090,
        name: "Prometheus",
        protocol: "TCP",
        description: "Prometheus metrics",
    },
    ServiceEntry {
        port: 9200,
        name: "Elasticsearch",
        protocol: "TCP",
        description: "Elasticsearch HTTP",
    },
    ServiceEntry {
        port: 9300,
        name: "ES cluster",
        protocol: "TCP",
        description: "Elasticsearch cluster",
    },
    ServiceEntry {
        port: 15672,
        name: "RabbitMQ UI",
        protocol: "TCP",
        description: "RabbitMQ management UI",
    },
    ServiceEntry {
        port: 27017,
        name: "MongoDB",
        protocol: "TCP",
        description: "MongoDB",
    },
    ServiceEntry {
        port: 27018,
        name: "MongoDB shard",
        protocol: "TCP",
        description: "MongoDB shard",
    },
];

pub async fn run(filter: Option<&str>, opts: &GlobalOpts) -> Result<()> {
    let query = filter.map(|f| f.to_lowercase());

    let filtered: Vec<&ServiceEntry> = SERVICES
        .iter()
        .filter(|s| {
            query.as_ref().is_none_or(|q| {
                s.name.to_lowercase().contains(q.as_str())
                    || s.description.to_lowercase().contains(q.as_str())
                    || s.port.to_string().contains(q.as_str())
            })
        })
        .collect();

    if opts.json {
        println!("{}", serde_json::to_string_pretty(&filtered)?);
        return Ok(());
    }

    println!();
    println!(
        "  {}  {}",
        "ℹ".bright_cyan(),
        "Well-known port assignments".bright_white().bold()
    );
    println!();

    let mut table = TableBuilder::new(vec!["PORT", "NAME", "PROTO", "DESCRIPTION"]);
    for s in &filtered {
        table.add_port_row(s.port, vec![s.name, s.protocol, s.description]);
    }

    println!("{}", table.render());
    println!(
        "\n  {} {} services listed",
        muted("→"),
        filtered.len().to_string().bright_white().bold()
    );
    println!();

    Ok(())
}
