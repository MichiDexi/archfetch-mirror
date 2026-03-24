use std::fs;
use std::io;
use std::env;
use std::process::Command;

const LINES_OFFSET : u16 = 1;
const LOGO_TEXT_OFFSET : u16 = 7;
const LOGO_EDGE_OFFSET : u16 = 1;
const SEPARATOR : Option<char> = Some('|');
const SEPARATOR_OFFSET : u16 = 2;

fn main() -> io::Result<()> {
	// Logo setup
	let args : Vec<String> = env::args().collect();
	let logo : String = fs::read_to_string(&args[1])?;
	let logo = parse_logo(&logo);
	let mut logo : Vec<String> = logo.lines().map(String::from).collect();

	for line in &mut logo {
		*line = repeat(' ', LOGO_EDGE_OFFSET) + &line.to_string();
	}

	let offset : u16 = longest_line_len(&logo.join("\n"));

	// Get data
	let mut list : Vec<String> = Vec::new();
	let data : Data = get_data();
	list.push(format!("CPU: {} @ {:.2} GHz", data.cpu_model, data.cpu_ghz));
	list.push(format!("Memory: {:.2}/{:.2} GiB", data.mem_used_frac, data.mem_total_frac));
	list.push(format!("OS: {} // {}", data.os, data.kernel));
	list.push(format!("Uptime: {:.2} hours", data.uptime as f64 / 3600.0));
	list.push(format!("Packages: {}", data.pkg_amount));
	list.push(format!("Shell: {}", data.pkg_shell));
	list.push(format!("Terminal: {}", data.pkg_term));
	list.push(format!("WM: {}", data.pkg_wm));

	// Print
	print!("\x1b[2J\x1b[H\x1b[{LINES_OFFSET}B");
	print!("{}", logo.join("\n"));
	print!("\x1b[0m");
	for i in 0..list.len() {
		print!("\x1b[{};{}H{}", LINES_OFFSET as usize+i+1, offset+LOGO_TEXT_OFFSET, list[i]);
	}
	if let Some(c) = SEPARATOR {
		let s_offset = (LOGO_TEXT_OFFSET) >> 1;
		for i in 0..list.len() {
			print!("\x1b[{};{}H{}", LINES_OFFSET as usize+i+1, offset+LOGO_TEXT_OFFSET-SEPARATOR_OFFSET, c);
		}
	}
	println!("\x1b[{};0H", std::cmp::max(logo.len(), list.len())+LINES_OFFSET as usize+3);
	Ok(())
}

fn parse_logo(logo : &str) -> String {
	let mut i : usize = 0;
	let mut build : String = String::new();
	let data : Vec<char> = logo.chars().collect();
	loop {
		if data[i] == '[' && data[i-1] != '\\' {
			let color : String = data[i+1..i+7].iter().collect();
			let r : u8 = u8::from_str_radix(&color[0..2], 16).expect("Invalid color codes");
			let g : u8 = u8::from_str_radix(&color[2..4], 16).expect("Invalid color codes");
			let b : u8 = u8::from_str_radix(&color[4..6], 16).expect("Invalid color codes");
			build.push_str(&format!("\x1b[38;2;{r};{g};{b}m"));
			i += 6;
		}
		else {
			if data[i] == '[' {
				build.pop();
			}
			build.push(data[i]);
		}
		i += 1;
		if i >= data.len() {
			break;
		}
	}
	build
}

fn visible_len(data : &str) -> usize {
	let mut len : usize = 0;
	let mut escape : bool = false;

	for c in data.chars() {
		if c == '\x1b' {
			escape = true;
		}
		if c == 'm' && escape {
			escape = false;
			continue;
		}
		if escape {
			continue;
		}
		len += 1;
	}

	len
}

fn longest_line_len(data : &str) -> u16 {
	let mut len : usize = 0;

	for line in data.lines() {
		let line_len = visible_len(line);
		if line_len > len {
			len = line_len;
		} 
	}

	len as u16
}

fn repeat(c : char, n : u16) -> String {
	let mut out : String = String::new();
	for _ in 0..n {
		out.push(c);
	}
	out
}

struct Data {
	cpu_model : String, cpu_ghz : f64,
	mem_total_frac : f64, mem_used_frac : f64,
	os : String, kernel : String,
	uptime : u64,
	pkg_shell : String, pkg_term : String, pkg_wm : String,
	pkg_amount : u64,
}

fn get_data() -> Data {
	// Fetching data
	let v = get_line("/proc/cpuinfo", "model name");
	let idx = v.find(':').unwrap();
	let cpu_model = v[idx+1..].to_string();
	
	let cpu_ghz = word("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq", 0).parse::<f64>().unwrap() / 1000.0 / 1000.0;
	
	let v = get_line("/proc/meminfo", "MemTotal");
	let idx = v.find(':').unwrap();
	let mem_total = v[idx+1..v.len()-3].trim().parse::<u64>().unwrap();
	let mem_total_frac = mem_total as f64 / 1024.0 / 1024.0;
	
	let v = get_line("/proc/meminfo", "MemAvailable");
	let idx = v.find(':').unwrap();
	let mem_used = mem_total - v[idx+1..v.len()-3].trim().parse::<u64>().unwrap();
	let mem_used_frac = mem_used as f64 / 1024.0 / 1024.0;
	
	let v = get_line("/etc/os-release", "PRETTY_NAME");
	let idx = v.find('=').unwrap();
	let os = v[idx+1..].to_string();
	
	let kernel = word("/proc/version", 2).to_string();
	let uptime = word("/proc/uptime", 0).to_string().parse::<f64>().unwrap() as u64;

	let shell = env::var("SHELL").unwrap();
	let terminal = env::var("TERM_PROGRAM").unwrap();
	let wm = env::var("XDG_CURRENT_DESKTOP").unwrap();


	// Converting pacman package data
	let o = Command::new("pacman")
		.arg("-Q")
		.output()
		.unwrap();
	let o = String::from_utf8(o.stdout).unwrap();
	let pkg_amount : u64 = o.lines().collect::<Vec<_>>().len() as u64;

	let o = Command::new("pacman").args(&["-Q", &path_word(&shell, '/', 3)]).output().unwrap();
	let pkg_shell = String::from_utf8(o.stdout).unwrap();

	let o = Command::new("pacman").args(&["-Q", &terminal]).output().unwrap();
	let pkg_term = String::from_utf8(o.stdout).unwrap();

	let o = Command::new("pacman").args(&["-Q", &wm]).output().unwrap();
	let pkg_wm = String::from_utf8(o.stdout).unwrap();
	

	// Outputting all that information
	Data {
		cpu_model, cpu_ghz,
		mem_total_frac, mem_used_frac, 
		os, kernel,
		uptime,
		pkg_shell, pkg_term, pkg_wm,
		pkg_amount,
	}
}

fn get_line(path : &str, search : &str) -> String {
	let data = fs::read_to_string(path).unwrap();
	let data : Vec<&str> = data.lines().collect();
	for line in data {
		if line.starts_with(search) {
			return line.to_string();
		}
	}
	String::new()
}

fn word(path : &str, word : usize) -> String {
	let data = fs::read_to_string(path).unwrap();
	let data : Vec<&str> = data.split_whitespace().collect();
	data[word].to_string()
}

fn path_word(data : &str, split : char, word : usize) -> String {
	let data : Vec<&str> = data.split(split).collect();
	data[word].to_string()
}
