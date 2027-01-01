// flags: --target=x86_64-pc-windows-msvc -c
// unsupported for x86_64-pc-windows-msvc: an over-aligned coroutine promise
// (Microsoft's coroutine_handle would read it 16 bytes into the frame.)
namespace std {
template <class R, class...> struct coroutine_traits { using promise_type = typename R::promise_type; };
template <class P = void> struct coroutine_handle {
    static coroutine_handle from_address(void *) noexcept { return {}; }
    static coroutine_handle from_promise(P &) { return {}; }
    operator coroutine_handle<>() const noexcept;
};
template <> struct coroutine_handle<void> {
    static coroutine_handle from_address(void *) noexcept { return {}; }
};
struct suspend_never {
    bool await_ready() noexcept { return true; }
    void await_suspend(coroutine_handle<>) noexcept {}
    void await_resume() noexcept {}
};
}

struct Task {
    struct alignas(32) promise_type {
        Task get_return_object() { return {}; }
        std::suspend_never initial_suspend() noexcept { return {}; }
        std::suspend_never final_suspend() noexcept { return {}; }
        void return_void() {}
        void unhandled_exception() {}
    };
};

Task run() { co_return; }
