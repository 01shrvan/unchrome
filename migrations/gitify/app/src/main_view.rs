use std::time::Duration;

use gpui::{
    AnyElement, App, ClipboardItem, Context, Entity, FocusHandle, Focusable, KeyBinding,
    KeyDownEvent, ListAlignment, ListOffset, ListState, MouseButton, MouseMoveEvent, MouseUpEvent,
    Pixels, ScrollHandle, SharedString, Subscription, Task, Window, actions, div, point,
    prelude::*, px,
};

use crate::filters::{Choice, Filters};
use crate::host::{Action, HostError, SampleHost};
use crate::inbox::{Inbox, Item};
use crate::links;
use crate::search::SearchToken;
use crate::settings::{Saved, Settings, SettingsFile, Toggle};
use crate::shortcuts::{Page, Shortcut};
use crate::text_input::{self, TextInput, TextInputEvent};
use crate::theme::{FONT, Theme};
use crate::time::now;
use crate::views::{Drag, Scrollable};

actions!(main_view, [FocusNext, FocusPrevious]);

pub const FETCH_TIME: u64 = 300;
pub const EXIT_TIME: u64 = 200;
pub const COPIED_TIME: u64 = 2000;
const USUAL_ITEM_HEIGHT: f32 = 48.;
const LINE_SCROLL: f32 = 40.;
const ALL_READ: [&str; 10] = ["🎉", "🎊", "🥳", "👏", "🙌", "😎", "🏖️", "🚀", "✨", "🏆"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Loading,
    Ready,
    Offline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchBox {
    Include,
    Exclude,
}

pub struct MainView {
    pub(crate) host: SampleHost,
    pub(crate) settings: Settings,
    pub(crate) filters: Filters,
    pub(crate) inbox: Inbox,
    pub(crate) items: Vec<Item>,
    pub(crate) list: ListState,
    list_width: Pixels,
    pub(crate) page: Page,
    pub(crate) page_scroll: ScrollHandle,
    pub(crate) status: Status,
    pub(crate) is_fetching: bool,
    pub(crate) copied: Option<String>,
    pub(crate) open_help: Option<SharedString>,
    pub(crate) all_read_emoji: &'static str,
    pub(crate) drag: Option<Drag>,
    include: Entity<TextInput>,
    exclude: Entity<TextInput>,
    file: SettingsFile,
    focus: FocusHandle,
    copy_timer: Task<()>,
    polling: Task<()>,
    _subscriptions: Vec<Subscription>,
}

pub fn bind_keys(cx: &mut App) {
    text_input::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
}

impl Focusable for MainView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl MainView {
    pub fn new(
        host: SampleHost,
        file: SettingsFile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let Saved { settings, filters } = file.load();
        cx.set_global(Theme::pick(settings.theme, window.appearance()));

        let include = cx.new(TextInput::new);
        let exclude = cx.new(TextInput::new);
        let mut subscriptions = vec![cx.observe_window_appearance(window, Self::apply_theme)];
        for (search_box, input) in [
            (SearchBox::Include, &include),
            (SearchBox::Exclude, &exclude),
        ] {
            let focus = input.focus_handle(cx);
            subscriptions.push(cx.subscribe(input, move |this, _, event, cx| {
                if matches!(event, TextInputEvent::BackspaceWhenEmpty) {
                    this.remove_last_token(search_box, cx);
                }
                cx.notify();
            }));
            subscriptions.push(cx.on_focus(&focus, window, |_, _, cx| cx.notify()));
            subscriptions.push(cx.on_blur(&focus, window, move |this, _, cx| {
                this.add_token(search_box, cx);
                cx.notify();
            }));
        }

        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let mut view = MainView {
            host,
            settings,
            filters,
            inbox: Inbox::default(),
            items: Vec::new(),
            list: ListState::new(0, ListAlignment::Top, px(200.)),
            list_width: px(0.),
            page: Page::Inbox,
            page_scroll: ScrollHandle::new(),
            status: Status::Loading,
            is_fetching: false,
            copied: None,
            open_help: None,
            all_read_emoji: ALL_READ[now() as usize % ALL_READ.len()],
            drag: None,
            include,
            exclude,
            file,
            focus,
            copy_timer: Task::ready(()),
            polling: Task::ready(()),
            _subscriptions: subscriptions,
        };
        view.refresh(cx);
        view.start_polling(cx);
        view
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.is_fetching {
            return;
        }
        self.is_fetching = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(FETCH_TIME))
                .await;
            this.update(cx, |this, cx| this.finish_refresh(cx)).ok();
        })
        .detach();
    }

    fn finish_refresh(&mut self, cx: &mut Context<Self>) {
        self.is_fetching = false;
        match self.host.fetch(&self.settings) {
            Ok(notifications) => {
                self.inbox.replace(notifications);
                self.status = Status::Ready;
            }
            Err(HostError::Offline | HostError::Refused) => self.status = Status::Offline,
        }
        self.rebuild(cx);
    }

    fn start_polling(&mut self, cx: &mut Context<Self>) {
        let wait = Duration::from_secs(u64::from(self.settings.fetch_minutes) * 60);
        self.polling = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(wait).await;
                if this.update(cx, |this, cx| this.refresh(cx)).is_err() {
                    break;
                }
            }
        });
    }

    fn rebuild(&mut self, cx: &mut Context<Self>) {
        let items = self
            .inbox
            .items(self.host.accounts.len(), &self.filters, &self.settings);
        let is_same = |(a, b): (&Item, &Item)| a.is_same_place(b);
        let start = self
            .items
            .iter()
            .zip(&items)
            .take_while(|pair| is_same(*pair))
            .count();
        let shortest = self.items.len().min(items.len()) - start;
        let end = self
            .items
            .iter()
            .rev()
            .zip(items.iter().rev())
            .take(shortest)
            .take_while(|pair| is_same(*pair))
            .count();
        let only_removed = start + end == items.len();

        if only_removed {
            self.list.splice(start..self.items.len() - end, 0);
        } else {
            let top = self.list.logical_scroll_top();
            let kept = self
                .items
                .get(top.item_ix)
                .and_then(|old| items.iter().position(|new| new.is_same_place(old)));
            self.list
                .reset_with_uniform_height(items.len(), px(USUAL_ITEM_HEIGHT));
            if let Some(item_ix) = kept {
                self.list.scroll_to(ListOffset {
                    item_ix,
                    offset_in_item: top.offset_in_item,
                });
            }
        }
        self.items = items;
        cx.notify();
    }

    pub(crate) fn is_everything_read(&self) -> bool {
        self.inbox
            .shown(&self.filters, &self.settings)
            .next()
            .is_none()
    }

    pub fn open(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(notification) = self.inbox.find(id) else {
            return;
        };
        let account = &self.host.accounts[notification.account];
        cx.open_url(&links::to_open(notification, account));

        let action = if self.settings.done_on_open && !self.settings.fetch_read {
            Action::Done
        } else {
            Action::Read
        };
        self.act(action, vec![id.to_string()], window, cx);
    }

    pub fn act(
        &mut self,
        action: Action,
        mut ids: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        ids.retain(|id| !self.inbox.leaving.contains(id));
        if self.settings.removes_after_action() {
            self.inbox.leaving.extend(ids.iter().cloned());
        }
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(EXIT_TIME))
                .await;
            this.update(cx, |this, cx| {
                for id in &ids {
                    this.finish_action(action, id);
                }
                this.rebuild(cx);
            })
            .ok();
        })
        .detach();
    }

    fn finish_action(&mut self, action: Action, id: &str) {
        let result = match action {
            Action::Unsubscribe => {
                let next = if self.settings.done_on_unsubscribe && !self.settings.fetch_read {
                    Action::Done
                } else {
                    Action::Read
                };
                self.host
                    .act(Action::Unsubscribe, id)
                    .and_then(|()| self.host.act(next, id))
            }
            Action::Read | Action::Done => self.host.act(action, id),
        };
        match result {
            Ok(()) => self.inbox.finish(id, &self.settings),
            Err(_) => self.inbox.fail(id, action),
        }
    }

    pub fn copy_link(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(notification) = self.inbox.find(id) else {
            return;
        };
        let account = &self.host.accounts[notification.account];
        let link = links::shareable(notification, account);
        cx.write_to_clipboard(ClipboardItem::new_string(link));

        self.copied = Some(id.to_string());
        self.copy_timer = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(COPIED_TIME))
                .await;
            this.update(cx, |this, cx| {
                this.copied = None;
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    pub(crate) fn toggle_account(&mut self, account: usize, cx: &mut Context<Self>) {
        self.inbox.toggle_account(account);
        self.rebuild(cx);
    }

    pub(crate) fn toggle_repository(&mut self, account: usize, name: &str, cx: &mut Context<Self>) {
        self.inbox.toggle_repository(account, name);
        self.rebuild(cx);
    }

    pub fn run(&mut self, shortcut: Shortcut, window: &mut Window, cx: &mut Context<Self>) {
        let account = &self.host.accounts[0];
        match shortcut {
            Shortcut::Home => self.go_home(window, cx),
            Shortcut::Notifications => cx.open_url(&account.url("notifications")),
            Shortcut::Issues => cx.open_url(&account.url("issues")),
            Shortcut::PullRequests => cx.open_url(&account.url("pulls")),
            Shortcut::FocusedMode => self.toggle_setting(Toggle::Participating, cx),
            Shortcut::Filters => self.toggle_page(Page::Filters, window, cx),
            Shortcut::Settings => self.toggle_page(Page::Settings, window, cx),
            Shortcut::Refresh => self.go_home(window, cx),
            Shortcut::Quit => cx.quit(),
        }
    }

    pub(crate) fn go_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show(Page::Inbox, window, cx);
        self.refresh(cx);
    }

    fn toggle_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == page {
            self.go_home(window, cx);
        } else {
            self.show(page, window, cx);
        }
    }

    fn show(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        self.open_help = None;
        self.page_scroll.set_offset(point(px(0.), px(0.)));
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(crate) fn change_settings(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Settings),
    ) {
        change(&mut self.settings);
        self.save();
        self.rebuild(cx);
    }

    pub(crate) fn toggle_setting(&mut self, toggle: Toggle, cx: &mut Context<Self>) {
        self.change_settings(cx, |settings| {
            let value = settings.toggle_mut(toggle);
            *value = !*value;
        });
        if matches!(
            toggle,
            Toggle::FetchAll | Toggle::FetchRead | Toggle::Participating | Toggle::Detailed
        ) {
            self.refresh(cx);
        }
    }

    pub(crate) fn change_interval(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Settings),
    ) {
        self.change_settings(cx, change);
        self.start_polling(cx);
    }

    pub(crate) fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.set_global(Theme::pick(self.settings.theme, window.appearance()));
        cx.refresh_windows();
    }

    fn save(&self) {
        let saved = Saved {
            settings: self.settings.clone(),
            filters: self.filters.clone(),
        };
        if let Err(error) = self.file.save(&saved) {
            eprintln!("{error:#}");
        }
    }

    pub(crate) fn toggle_filter(&mut self, choice: Choice, cx: &mut Context<Self>) {
        self.filters.toggle(choice);
        self.filters_changed(cx);
    }

    pub(crate) fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.filters = Filters::default();
        self.include.update(cx, TextInput::clear);
        self.exclude.update(cx, TextInput::clear);
        self.filters_changed(cx);
    }

    fn filters_changed(&mut self, cx: &mut Context<Self>) {
        self.save();
        self.rebuild(cx);
    }

    pub(crate) fn search_input(&self, search_box: SearchBox) -> &Entity<TextInput> {
        match search_box {
            SearchBox::Include => &self.include,
            SearchBox::Exclude => &self.exclude,
        }
    }

    pub(crate) fn search_tokens(&self, search_box: SearchBox) -> &Vec<String> {
        match search_box {
            SearchBox::Include => &self.filters.include,
            SearchBox::Exclude => &self.filters.exclude,
        }
    }

    fn search_tokens_mut(&mut self, search_box: SearchBox) -> &mut Vec<String> {
        match search_box {
            SearchBox::Include => &mut self.filters.include,
            SearchBox::Exclude => &mut self.filters.exclude,
        }
    }

    pub(crate) fn add_token(&mut self, search_box: SearchBox, cx: &mut Context<Self>) -> bool {
        let input = self.search_input(search_box).clone();
        let Some(token) = SearchToken::parse(input.read(cx).text()) else {
            return false;
        };
        let token = token.text();
        let tokens = self.search_tokens_mut(search_box);
        if tokens.contains(&token) {
            return false;
        }
        tokens.push(token);
        input.update(cx, TextInput::clear);
        self.filters_changed(cx);
        true
    }

    pub(crate) fn remove_token(
        &mut self,
        search_box: SearchBox,
        token: &str,
        cx: &mut Context<Self>,
    ) {
        self.search_tokens_mut(search_box)
            .retain(|existing| existing != token);
        self.filters_changed(cx);
    }

    fn remove_last_token(&mut self, search_box: SearchBox, cx: &mut Context<Self>) {
        self.search_tokens_mut(search_box).pop();
        self.filters_changed(cx);
    }

    fn is_typing(&self, window: &Window, cx: &App) -> bool {
        self.include.focus_handle(cx).is_focused(window)
            || self.exclude.focus_handle(cx).is_focused(window)
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if key == "escape" {
            if self.open_help.take().is_none() {
                window.minimize_window();
            }
            cx.notify();
            return;
        }
        if self.is_typing(window, cx) {
            return;
        }
        if self.scroll_with_key(key, cx) {
            return;
        }
        if let Some(shortcut) = Shortcut::from_keystroke(&event.keystroke, self.page) {
            cx.stop_propagation();
            self.run(shortcut, window, cx);
        }
    }

    fn scroll_target(&self) -> Scrollable {
        match self.page {
            Page::Inbox => Scrollable::List(self.list.clone()),
            Page::Filters | Page::Settings => Scrollable::Page(self.page_scroll.clone()),
        }
    }

    fn redraw_if_length_changes(&self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.scroll_target();
        let length = target.max_offset();
        cx.defer_in(window, move |_, _, cx| {
            if target.max_offset() != length {
                cx.notify();
            }
        });
    }

    fn scroll_with_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let target = self.scroll_target();
        let page = target.viewport().size.height * 0.9;
        let offset = target.offset();
        let next = match key {
            "up" => offset - px(LINE_SCROLL),
            "down" => offset + px(LINE_SCROLL),
            "pageup" => offset - page,
            "pagedown" => offset + page,
            "home" => px(0.),
            "end" => {
                target.scroll_to_end();
                cx.notify();
                return true;
            }
            _ => return false,
        };
        target.scroll_to(next);
        cx.notify();
        true
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(drag) = &self.drag {
            drag.move_to(event.position.y);
            cx.notify();
        }
    }

    pub(crate) fn estimate_heights(&mut self) {
        let width = self.list.viewport_bounds().size.width;
        if width != self.list_width {
            self.list_width = width;
            self.list = self
                .list
                .clone()
                .with_uniform_item_height(px(USUAL_ITEM_HEIGHT));
        }
    }

    fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        if let Some(drag) = self.drag.take() {
            drag.finish();
        }
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        self.redraw_if_length_changes(window, cx);
        let page: AnyElement = match self.page {
            Page::Inbox => self.inbox_page(cx),
            Page::Filters => self.filters_page(window, cx).into_any_element(),
            Page::Settings => self.settings_page(cx).into_any_element(),
        };

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::mouse_up))
            .flex()
            .size_full()
            .font_family(FONT)
            .text_sm()
            .line_height(px(20.))
            .bg(theme.background)
            .text_color(theme.text)
            .child(self.sidebar(cx))
            .child(div().flex_1().min_w_0().h_full().child(page))
    }
}
