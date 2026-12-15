pub const ACTION_NONE: u8 = 0;
pub const ACTION_CALLBACK: u8 = 1;
pub const ACTION_ARM: u8 = 5;
const ACTION_TRIGGER: u8 = 7;

pub struct State {
    pub armed: u8,
    pub triggered: u8,
    callback_sent: u8,
}

impl State {
    pub fn reset(&mut self) {
        self.armed = 0;
        self.triggered = 0;
        self.callback_sent = 0;
    }
}

#[inline(never)]
pub fn action(
    event: u8,
    request_type: u8,
    request: u8,
    value: u16,
    index: u16,
    length: usize,
    state: &mut State,
) -> u8 {
    if event == 1 {
        state.reset();
        return ACTION_NONE;
    }
    if event == 2 {
        if state.armed != 0 && state.triggered == 0 {
            state.armed = 0;
            state.triggered = 1;
            return ACTION_TRIGGER;
        }
        return ACTION_NONE;
    }
    if event != 0 || request_type & 0x7f != 0x40 {
        return ACTION_NONE;
    }
    if request_type == 0xc0 && request == 0x52 && value == 0 && index == 0 && length == 4 {
        state.callback_sent = 1;
        return ACTION_CALLBACK;
    }
    if request_type == 0x40 && request == 0x50 && state.callback_sent != 0 && length == 0 {
        state.armed = 1;
        return ACTION_ARM;
    }
    ACTION_NONE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_call(state: &mut State, rt: u8, req: u8, val: u16, idx: u16, len: usize) -> u8 {
        action(0, rt, req, val, idx, len, state)
    }

    #[test]
    fn callback_then_arm() {
        let mut state = State { armed: 0, triggered: 0, callback_sent: 0 };
        assert_eq!(setup_call(&mut state, 0xc0, 0x52, 0, 0, 4), ACTION_CALLBACK);
        assert_eq!(state.callback_sent, 1);
        assert_eq!(setup_call(&mut state, 0x40, 0x50, 0, 0, 0), ACTION_ARM);
        assert_eq!(state.armed, 1);
    }

    #[test]
    fn arm_rejected_before_callback() {
        let mut state = State { armed: 0, triggered: 0, callback_sent: 0 };
        assert_eq!(setup_call(&mut state, 0x40, 0x50, 0, 0, 0), ACTION_NONE);
        assert_eq!(state.armed, 0);
    }

    #[test]
    fn trigger_after_arm() {
        let mut state = State { armed: 1, triggered: 0, callback_sent: 1 };
        assert_eq!(action(2, 0, 0, 0, 0, 0, &mut state), ACTION_TRIGGER);
        assert_eq!(state.triggered, 1);
        assert_eq!(state.armed, 0);
    }

    #[test]
    fn reset_clears_state() {
        let mut state = State { armed: 1, triggered: 1, callback_sent: 1 };
        assert_eq!(action(1, 0, 0, 0, 0, 0, &mut state), ACTION_NONE);
        assert_eq!(state.armed, 0);
        assert_eq!(state.triggered, 0);
        assert_eq!(state.callback_sent, 0);
    }
}
