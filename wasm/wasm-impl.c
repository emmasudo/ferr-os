#include "libc.h"
#include "wasm-impl.h"
#include <stdbool.h>

void wasm_rt_init(void) {}

bool wasm_rt_is_initialized(void) {
    return true;
}

void wasm_rt_free(void){}


void wasm_rt_trap(wasm_rt_trap_t code) {
    const char msg[] = "Trap!\n";
    print((const uint8_t*)msg, sizeof(msg)-1);
    print_int(code);
    restart();
}

void wasm_rt_allocate_memory(wasm_rt_memory_t* mem,
                             uint32_t initial_pages,
                             uint32_t max_pages,
                             bool is64,
                             uint32_t page_size) {
	  uint64_t initial_size = (uint64_t)initial_pages * (uint64_t)page_size;
	  memset(mem, 0, sizeof(*mem));
	
	  mem->page_size = page_size;
	  mem->pages = initial_pages;
	  mem->max_pages = max_pages;
	  mem->is64 = is64;
	  mem->size = initial_size;

	  if (initial_size == 0) {
		    mem->data = NULL;
		    mem->data_end = NULL;
		    return;
	  }

	  mem->data = (uint8_t *) kmalloc((uint32_t)initial_size);
	  if (!mem->data) {
        const char msg[] = "Failed to allocate linear memory.\n";
        print((const uint8_t*)msg, sizeof(msg)-1);
		    mem->pages = 0;
		    mem->size = 0;
		    mem->data_end = NULL;
		    return;
	  }
	  mem->data_end = mem->data + initial_size;
}

uint64_t wasm_rt_grow_memory(wasm_rt_memory_t* mem, uint64_t pages) {
    uint64_t old_pages = mem->size / mem->page_size;
    uint64_t new_pages = old_pages + pages;

    if (new_pages > mem->max_pages) {
        return UINT32_MAX;
    }

    uint64_t new_size = new_pages * mem->page_size;

    uint8_t* new_data = (uint8_t*) kmalloc((uint32_t)new_size);

    if (!new_data) {
        return UINT32_MAX;
    }

    memcpy(new_data, mem->data, mem->size);
    mem->data = new_data;
    mem->size = new_size;

    return old_pages;
}

void wasm_rt_free_memory(wasm_rt_memory_t* mem) {}

void wasm_rt_allocate_funcref_table(wasm_rt_funcref_table_t* table,
                                    uint32_t elements,
                                    uint32_t max_elements) {
    if (!table) {
		    return;
	    }
    table->data = NULL;
	  table->size = 0;
	  table->max_size = max_elements;

	  if (elements == 0) {
		    return;
	  }
	  size_t bytes = (size_t)elements * sizeof(wasm_rt_funcref_t);
	  table->data = (wasm_rt_funcref_t*) kmalloc(bytes);
	  if (!table->data) {
		    const char msg[] = "Failed to allocate funcref table.\n";
        print((const uint8_t*)msg, sizeof(msg)-1);
		    table->size = 0;
		    table->max_size = max_elements;
		    return;
	  }
	  table->size = elements;
}

void wasm_rt_free_funcref_table(wasm_rt_funcref_table_t* table) {}

static uint64_t wasm_rt_fuel = 0;

void wasm_rt_set_fuel(uint64_t fuel) {
    wasm_rt_fuel = fuel;
}

uint64_t wasm_rt_get_fuel(void) {
  	return wasm_rt_fuel;
}

void wasm_rt_consume_fuel(uint64_t n) {
	if (__builtin_expect(!!(n > wasm_rt_fuel), 0)) {
		wasm_rt_trap(WASM_RT_TRAP_FUEL_EXHAUSTION);
		return;
	}
	wasm_rt_fuel -= n;
}

