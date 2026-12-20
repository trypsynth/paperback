//! One-shot timers that let go of their handler once they have run.
use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use wxdragon::{event::EventToken, prelude::*, timer::Timer};

type Pending<T> = Rc<RefCell<Option<(Timer<T>, Box<dyn FnOnce()>)>>>;

/// Runs `action` once, `delay_ms` from now, or straight away when the timer won't start.
/// Dropping a `Timer` leaves its handler bound to `owner`, which kept everything the handler held alive as long as the window, so the handler unbinds itself as it runs.
pub fn after<T>(owner: &T, delay_ms: i32, action: impl FnOnce() + 'static)
where
	T: WxEvtHandler + Copy + 'static,
{
	let timer = Timer::new(owner);
	let pending: Pending<T> = Rc::new(RefCell::new(None));
	let token = Rc::new(Cell::new(EventToken::INVALID_TOKEN));
	let (pending_for_tick, token_for_tick, owner_for_tick) = (Rc::clone(&pending), Rc::clone(&token), *owner);
	token.set(timer.on_tick(move |_event| {
		let Some((timer, action)) = pending_for_tick.borrow_mut().take() else { return };
		let (owner, token) = (owner_for_tick, token_for_tick.get());
		// Unbinding drops this closure, so nothing it captured is touched after it.
		owner.unbind(token);
		drop(timer);
		action();
	}));
	if timer.start(delay_ms, true) {
		*pending.borrow_mut() = Some((timer, Box::new(action)));
	} else {
		owner.unbind(token.get());
		action();
	}
}
