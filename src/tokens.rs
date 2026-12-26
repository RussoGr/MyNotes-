//! Resaltado de sintaxis sencillo (misma idea que el del HTML original).
//! Devuelve, por línea, una lista de (texto, columna, tipo).
//! Tipos: 0 normal · 1 palabra clave · 2 cadena · 3 comentario · 4 número · 5 función · 6 variable

pub type Span = (String, i32, i32);

const KEYWORDS: &[&str] = &[
    "function", "const", "let", "var", "return", "if", "else", "elif", "for", "while", "switch", "case",
    "break", "continue", "class", "import", "export", "try", "catch", "except", "finally", "throw",
    "raise", "async", "await", "def", "lambda", "None", "True", "False", "null", "undefined", "true",
    "false", "this", "new", "self", "print", "echo", "sudo", "npm", "pip", "git", "chmod", "mkdir", "fi",
    "then", "done", "esac", "yield", "typeof", "console", "require", "fn", "let", "mut", "pub", "use",
];

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn highlight(text: &str) -> Vec<Vec<Span>> {
    let mut out = Vec::new();
    let mut in_block = false;
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let ch: Vec<char> = line.chars().collect();
        let n = ch.len();
        // (inicio, fin, tipo)
        let mut spans: Vec<(usize, usize, i32)> = Vec::new();
        let mut i = 0usize;
        let mut plain = 0usize;
        macro_rules! flush {
            ($upto:expr) => {
                if $upto > plain {
                    spans.push((plain, $upto, 0));
                }
            };
        }
        while i < n {
            if in_block {
                let mut j = i;
                let mut end = n;
                while j + 1 < n {
                    if ch[j] == '*' && ch[j + 1] == '/' {
                        end = j + 2;
                        in_block = false;
                        break;
                    }
                    j += 1;
                }
                spans.push((i, end, 3));
                i = end;
                plain = i;
                continue;
            }
            let c = ch[i];
            let next = if i + 1 < n { Some(ch[i + 1]) } else { None };
            if c == '/' && next == Some('*') {
                flush!(i);
                in_block = true;
                // se procesa en la siguiente vuelta como comentario de bloque (saltando "/*")
                let mut j = i + 2;
                let mut end = n;
                while j + 1 < n {
                    if ch[j] == '*' && ch[j + 1] == '/' {
                        end = j + 2;
                        in_block = false;
                        break;
                    }
                    j += 1;
                }
                spans.push((i, end, 3));
                i = end;
                plain = i;
                continue;
            }
            if c == '/' && next == Some('/') && (i == 0 || ch[i - 1] != ':') {
                flush!(i);
                spans.push((i, n, 3));
                i = n;
                plain = n;
                continue;
            }
            if c == '#' && matches!(next, None | Some(' ') | Some('\t') | Some('!')) {
                flush!(i);
                spans.push((i, n, 3));
                i = n;
                plain = n;
                continue;
            }
            if c == '"' || c == '\'' || c == '`' {
                let prev_word = i > 0 && is_word(ch[i - 1]);
                if !(c == '\'' && prev_word) {
                    let mut j = i + 1;
                    let mut close = None;
                    while j < n {
                        if ch[j] == '\\' {
                            j += 2;
                            continue;
                        }
                        if ch[j] == c {
                            close = Some(j);
                            break;
                        }
                        j += 1;
                    }
                    if let Some(e) = close {
                        flush!(i);
                        spans.push((i, e + 1, 2));
                        i = e + 1;
                        plain = i;
                        continue;
                    } else if c == '`' {
                        flush!(i);
                        spans.push((i, n, 2));
                        i = n;
                        plain = n;
                        continue;
                    }
                }
                i += 1;
                continue;
            }
            if c.is_ascii_digit() && !(i > 0 && (is_word(ch[i - 1]) || ch[i - 1] == '$')) {
                let mut j = i;
                while j < n && ch[j].is_ascii_digit() {
                    j += 1;
                }
                if j + 1 < n && ch[j] == '.' && ch[j + 1].is_ascii_digit() {
                    j += 1;
                    while j < n && ch[j].is_ascii_digit() {
                        j += 1;
                    }
                }
                if j >= n || !is_word(ch[j]) {
                    flush!(i);
                    spans.push((i, j, 4));
                    i = j;
                    plain = i;
                    continue;
                }
                i = j;
                continue;
            }
            if c == '$' && next.map_or(false, |x| x.is_alphabetic() || x == '_') {
                flush!(i);
                let mut j = i + 1;
                while j < n && is_word(ch[j]) {
                    j += 1;
                }
                spans.push((i, j, 6));
                i = j;
                plain = i;
                continue;
            }
            if c.is_alphabetic() || c == '_' {
                let mut j = i;
                while j < n && is_word(ch[j]) {
                    j += 1;
                }
                let w: String = ch[i..j].iter().collect();
                let prev_dollar = i > 0 && ch[i - 1] == '$';
                if !prev_dollar {
                    if KEYWORDS.contains(&w.as_str()) {
                        flush!(i);
                        spans.push((i, j, 1));
                        plain = j;
                    } else if j < n && ch[j] == '(' {
                        flush!(i);
                        spans.push((i, j, 5));
                        plain = j;
                    }
                }
                i = j;
                continue;
            }
            i += 1;
        }
        flush!(n);
        // dividir por espacios: cada pieza lleva su columna
        let mut row: Vec<Span> = Vec::new();
        for (a, b, k) in spans {
            let mut s = a;
            while s < b {
                while s < b && ch[s].is_whitespace() {
                    s += 1;
                }
                if s >= b {
                    break;
                }
                let mut e = s;
                // las cadenas y comentarios conservan sus espacios internos
                if k == 2 || k == 3 {
                    e = b;
                    while e > s && ch[e - 1].is_whitespace() {
                        e -= 1;
                    }
                } else {
                    while e < b && !ch[e].is_whitespace() {
                        e += 1;
                    }
                }
                row.push((ch[s..e].iter().collect(), s as i32, k));
                s = e;
            }
        }
        out.push(row);
    }
    out
}
