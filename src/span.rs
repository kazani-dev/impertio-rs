use std::sync::Arc;

#[derive(Eq, PartialEq, Debug)]
pub struct Source {
    pub name: String,
    pub body: String,
}

impl Source {
    pub fn new(name: impl ToString, body: impl ToString) -> Arc<Self> {
        Arc::new(Self {
            name: name.to_string(),
            body: body.to_string(),
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Span {
    pub source: Arc<Source>,
    pub begin: usize,
    pub end: usize,
}

impl Span {
    pub fn new(source: Arc<Source>) -> Self {
        Self {
            source,
            begin: 0,
            end: 0,
        }
    }

    pub fn length(&self) -> usize {
        self.end - self.begin
    }

    pub fn content(&self) -> Option<&str> {
        self.source.body.get(self.begin..self.end)
    }

    pub fn char(&self) -> Option<char> {
        self.source
            .body
            .get(self.end..)
            .and_then(|s| s.chars().nth(0))
    }

    pub fn bump(&mut self, c: char) {
        self.end += c.len_utf8();
    }

    pub fn has(&self, string: &str) -> bool {
        if self.end + string.len() > self.source.body.len() {
            return false;
        }

        &self.source.body[self.end..(self.end + string.len())] == string
    }

    pub fn accept(&mut self, string: &str) -> bool {
        if self.has(string) {
            for char in string.chars() {
                self.bump(char);
            }

            return true;
        }

        false
    }

    pub fn yank(&mut self) {
        self.begin = self.end;
    }

    pub fn finalize(&mut self) -> Self {
        let this = self.clone();

        self.yank();

        this
    }

    pub fn at_end(&self) -> bool {
        self.char().is_none()
    }

    pub fn is_empty(&self) -> bool {
        self.length() == 0
    }
}
