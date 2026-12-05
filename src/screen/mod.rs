use async_trait::async_trait;

pub mod explorer;

#[async_trait]
pub trait Screen {
    async fn render(&mut self) -> String;
    async fn update(&mut self, ctx: &mut Context, new: String);
}

pub struct Manager {
    screens: Vec<Box<dyn Screen>>,
    last: String,
}

impl Manager {
    pub fn new(screen: impl Screen + 'static) -> Self {
        Self {
            screens: vec![Box::new(screen)],
            last: String::new(),
        }
    }

    pub async fn render(&mut self) -> &str {
        let screen = self.screens.last_mut().unwrap();
        self.last = screen.render().await;

        &self.last
    }

    pub async fn update(&mut self, new: String) -> Context {
        let mut ctx = Context::default();
        if new == self.last {
            return ctx;
        }

        let screen = self.screens.last_mut().unwrap();
        screen.update(&mut ctx, new).await;
        ctx
    }
}

#[derive(Default)]
pub struct Context {
    pub redraw: bool,
    pub quit: bool,
}

impl Context {
    pub fn redraw(&mut self) {
        self.redraw = true;
    }

    pub fn quit(&mut self) {
        self.quit = true;
    }
}
