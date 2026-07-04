use linked_list_allocator::LockedHeap;

#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

unsafe extern "C" {
    static mut __heap_start: u8;
    static __heap_end: u8;
}

pub fn init_allocator() {
    let heap_start = &raw mut __heap_start;
    let heap_end = &raw const __heap_end;

    let heap_size = heap_end.addr() - heap_start.addr();

    unsafe {
        ALLOCATOR.lock().init(heap_start, heap_size);
    }
}

