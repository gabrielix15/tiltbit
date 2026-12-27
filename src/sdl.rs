use std::ffi::{c_char, c_int, c_void};
pub type Handle = *mut c_void;
#[repr(C, align(8))]
pub struct Event {
    pub bytes: [u8; 56],
}
#[repr(C)]
pub struct AudioSpec {
    pub freq: c_int,
    pub format: u16,
    pub channels: u8,
    pub silence: u8,
    pub samples: u16,
    pub padding: u16,
    pub size: u32,
    pub callback: Option<unsafe extern "C" fn(*mut c_void, *mut u8, c_int)>,
    pub userdata: *mut c_void,
}
extern "C" {
    pub fn SDL_Init(flags: u32) -> c_int;
    pub fn SDL_Quit();
    pub fn SDL_GetError() -> *const c_char;
    pub fn SDL_CreateWindow(
        title: *const c_char,
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
        flags: u32,
    ) -> Handle;
    pub fn SDL_DestroyWindow(window: Handle);
    pub fn SDL_SetWindowFullscreen(window: Handle, flags: u32) -> c_int;
    pub fn SDL_CreateRenderer(window: Handle, index: c_int, flags: u32) -> Handle;
    pub fn SDL_DestroyRenderer(renderer: Handle);
    pub fn SDL_RenderSetLogicalSize(renderer: Handle, w: c_int, h: c_int) -> c_int;
    pub fn SDL_CreateTexture(
        renderer: Handle,
        format: u32,
        access: c_int,
        w: c_int,
        h: c_int,
    ) -> Handle;
    pub fn SDL_DestroyTexture(texture: Handle);
    pub fn SDL_UpdateTexture(
        texture: Handle,
        rect: *const c_void,
        pixels: *const c_void,
        pitch: c_int,
    ) -> c_int;
    pub fn SDL_RenderClear(renderer: Handle) -> c_int;
    pub fn SDL_RenderCopy(
        renderer: Handle,
        texture: Handle,
        src: *const c_void,
        dst: *const c_void,
    ) -> c_int;
    pub fn SDL_RenderPresent(renderer: Handle);
    pub fn SDL_PollEvent(event: *mut Event) -> c_int;
    pub fn SDL_OpenAudioDevice(
        device: *const c_char,
        capture: c_int,
        desired: *const AudioSpec,
        obtained: *mut AudioSpec,
        allowed: c_int,
    ) -> u32;
    pub fn SDL_PauseAudioDevice(device: u32, pause: c_int);
    pub fn SDL_QueueAudio(device: u32, data: *const c_void, len: u32) -> c_int;
    pub fn SDL_GetQueuedAudioSize(device: u32) -> u32;
    pub fn SDL_CloseAudioDevice(device: u32);
}
