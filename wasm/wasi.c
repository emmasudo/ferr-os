#include "libc.h"

#include "wasm-rt.h"
#include "wasi-api.h"

#include "ffmpeg.h"

typedef uint32_t u32;
typedef uint64_t u64;

static uint32_t wav_offset = 0;

//extern uint8_t __wav_start__[];
//extern uint8_t __wav_end__[];

extern uint8_t _binary_rickroll_wav_start[];
extern uint8_t _binary_rickroll_wav_end[];
extern uint8_t _binary_rickroll_wav_size;

#define WAV_SIZE _binary_rickroll_wav_size

void* convert_to_ptr(struct w2c_wasi__snapshot__preview1* module, u32 ptr) {
    return (void *) (((w2c_ffmpeg*) (module))->w2c_memory.data + ptr);
}

/* import: 'wasi_snapshot_preview1' 'args_get' */
u32 w2c_wasi__snapshot__preview1_args_get(struct w2c_wasi__snapshot__preview1* module, u32 argv_ptr, u32 argv_buf_ptr) {
    const char msg[] = "args get\n";
    print((const uint8_t*)msg, 0);
    uint32_t argc = 8;
    const char* args[] = {
        "ffmpeg\0", "-i\0", "rickroll.wav\0", "-ar\0", "8000\0", "-f\0", "wav\0", "pipe:1\0"
    };
    uint32_t* arg_loc_ptr = (uint32_t*)convert_to_ptr(module, argv_ptr);
    uint32_t buf_offset = argv_buf_ptr;
    char* arg_ptr = (char*)convert_to_ptr(module, argv_buf_ptr);
    for (uint32_t i = 0; i < argc; i++) {
        *arg_loc_ptr = buf_offset;
        const char* str = args[i];
        size_t len = strlen(str) + 1;
        memcpy(arg_ptr, str, len);
        
        arg_loc_ptr++;
        buf_offset += len;
        arg_ptr += len;
    }
    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'args_sizes_get' */
u32 w2c_wasi__snapshot__preview1_args_sizes_get(struct w2c_wasi__snapshot__preview1* module, u32 num_argument_ptr, u32 size_argument_ptr) {
    const char msg[] = "args sizes get\n";
    print((const uint8_t*)msg, 0);
    uint32_t argc = 8;
    const char* args[] = {
        "ffmpeg\0", "-i\0", "rickroll.wav\0", "-ar\0", "8000\0", "-f\0", "wav\0", "pipe:1\0"
    };
    /*
    *(uint32_t*)convert_to_ptr(module, num_argument_ptr) = argc;
    uint32_t* arg_size_ptr = (uint32_t*)convert_to_ptr(module, size_argument_ptr);
    for (uint32_t i = 0; i < argc; i++) {
        const char* str = args[i];
        size_t len = strlen(str) + 1;
        *arg_size_ptr = (uint32_t) len;
        arg_size_ptr++;
    }*/
    *(uint32_t*)convert_to_ptr(module, num_argument_ptr) = argc;
    uint32_t total_size = 0;
    for (uint32_t i = 0; i < argc; i++) {
        const char* str = args[i];
        total_size += strlen(str) + 1;
    }
    *(uint32_t*)convert_to_ptr(module, size_argument_ptr) = total_size;
    return __WASI_ERRNO_SUCCESS;

}

/* import: 'wasi_snapshot_preview1' 'clock_time_get' */
u32 w2c_wasi__snapshot__preview1_clock_time_get(struct w2c_wasi__snapshot__preview1* module, u32 id, u64 precision, u32 retptr0) {
    const char msg[] = "clock time get\n";
    print((const uint8_t*)msg, 0);

    uint32_t* retptr0_ptr = (uint32_t*)convert_to_ptr(module, retptr0);
    *retptr0_ptr = 0;
    return __WASI_ERRNO_SUCCESS; 
}

/* import: 'wasi_snapshot_preview1' 'environ_get' */
u32 w2c_wasi__snapshot__preview1_environ_get(struct w2c_wasi__snapshot__preview1* module, u32 environ, u32 environ_buf) {
    const char msg[] = "environ get\n";
    print((const uint8_t*)msg, 0);

    return __WASI_ERRNO_FAULT;
}

/* import: 'wasi_snapshot_preview1' 'environ_sizes_get' */
u32 w2c_wasi__snapshot__preview1_environ_sizes_get(struct w2c_wasi__snapshot__preview1* module, u32 retptr0, u32 retptr1) {
    const char msg[] = "environ sizes get\n";
    print((const uint8_t*)msg, 0);

    uint32_t* retptr0_ptr = (uint32_t*)convert_to_ptr(module, retptr0);
    *retptr0_ptr = 0;
    uint32_t* retptr1_ptr = (uint32_t*)convert_to_ptr(module, retptr1);
    *retptr1_ptr = 0;
    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'fd_close' */
u32 w2c_wasi__snapshot__preview1_fd_close(struct w2c_wasi__snapshot__preview1* module, u32 fd) {
    const char msg[] = "fd close\n";
    print((const uint8_t*)msg, 0);

    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'fd_fdstat_get' */
u32 w2c_wasi__snapshot__preview1_fd_fdstat_get(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 retptr0) {
    const char msg[] = "fdstat get\n";
    print((const uint8_t*)msg, 0);

    struct __wasi_fdstat_t stat;
    if (fd == 0) {
        //stdin
        stat.fs_filetype = __WASI_FILETYPE_CHARACTER_DEVICE;
        stat.fs_rights_base = __WASI_RIGHTS_FD_READ;
        stat.fs_rights_inheriting = __WASI_RIGHTS_FD_READ;
        stat.fs_flags = 0;
    } else if (fd == 1) {
        //stdout
        stat.fs_filetype = __WASI_FILETYPE_CHARACTER_DEVICE;
        stat.fs_rights_base = __WASI_RIGHTS_FD_WRITE;
        stat.fs_rights_inheriting = __WASI_RIGHTS_FD_WRITE;
        stat.fs_flags = 0;
    } else if (fd == 2) {
        //stderr
        stat.fs_filetype = __WASI_FILETYPE_CHARACTER_DEVICE;
        stat.fs_rights_base = __WASI_RIGHTS_FD_WRITE;
        stat.fs_rights_inheriting = __WASI_RIGHTS_FD_WRITE;
        stat.fs_flags = 0;     
    } else if (fd == 3) {
        stat.fs_filetype = __WASI_FILETYPE_DIRECTORY;
        stat.fs_rights_base = __WASI_RIGHTS_FD_READ | __WASI_RIGHTS_FD_WRITE | __WASI_RIGHTS_FD_READDIR;
        stat.fs_rights_inheriting = __WASI_RIGHTS_FD_READ | __WASI_RIGHTS_FD_WRITE | __WASI_RIGHTS_FD_READDIR;
        stat.fs_flags = 0;
    } else {
        return __WASI_ERRNO_FAULT;
    }
    struct __wasi_fdstat_t* retptr = (struct __wasi_fdstat_t*)convert_to_ptr(module, retptr0);
    *retptr = stat;
    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'fd_fdstat_set_flags' */
u32 w2c_wasi__snapshot__preview1_fd_fdstat_set_flags(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 fd_flags) {
    const char msg[] = "fdstat set flags\n";
    print((const uint8_t*)msg, 0);

    return __WASI_ERRNO_FAULT;
}

/* import: 'wasi_snapshot_preview1' 'fd_filestat_get' */
u32 w2c_wasi__snapshot__preview1_fd_filestat_get(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 retptr0) {
    const char msg[] = "filestat get\n";
    print((const uint8_t*)msg, 0);

    struct __wasi_filestat_t stat;
    stat.dev = 1;
    stat.nlink = 1;
    stat.size = 0;//?
    stat.atim = 1757913961613440734;
    stat.mtim = 1757913961613440734;
    stat.ctim = 1757913961613440734;
    stat.filetype = __WASI_FILETYPE_REGULAR_FILE;
    struct __wasi_filestat_t* retptr = (struct __wasi_filestat_t*)convert_to_ptr(module, retptr0);
    (*retptr) = stat;
    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'fd_prestat_dir_name' */
u32 w2c_wasi__snapshot__preview1_fd_prestat_dir_name(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 path, u32 pathlen) {
    const char msg[] = "prestat dir name\n";
    print((const uint8_t*)msg, 0);
    if (fd == 3) {
        char* buf = convert_to_ptr(module, path);
        buf[0] = '.';
        return __WASI_ERRNO_SUCCESS;
    }
    return __WASI_ERRNO_BADF;
}

/* import: 'wasi_snapshot_preview1' 'fd_prestat_get' */
u32 w2c_wasi__snapshot__preview1_fd_prestat_get(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 retptr0) {
    const char msg[] = "prestat get\n";
    print((const uint8_t*)msg, 0);
    print_int(fd);

    if (fd > 3) {
        return __WASI_ERRNO_BADF;
    }
    struct __wasi_prestat_t stat;
    stat.tag = __WASI_PREOPENTYPE_DIR;
    if (fd == 0) {
        //stdin
        stat.u.dir.pr_name_len = 5;
    } else if (fd == 1 || fd == 2) {
        //stdout or stderr
        stat.u.dir.pr_name_len = 6;
    } else {
        //.
        stat.u.dir.pr_name_len = 1;
    }
    struct __wasi_prestat_t* retptr = (struct __wasi_prestat_t*)convert_to_ptr(module, retptr0);
    (*retptr) = stat;
    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'fd_read' */
u32 w2c_wasi__snapshot__preview1_fd_read(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 iovs, u32 iovs_len, u32 retptr0) {
    const char msg[] = "fd read\n";
    print((const uint8_t*)msg, 0);

    uint64_t num_buffers = iovs_len;
    __wasi_iovec_t* buf_array = (__wasi_iovec_t*)convert_to_ptr(module, iovs);
    uint64_t total_bytes_read = 0;
    while (num_buffers > 0) {
        uint32_t buffer_ptr = buf_array->buf;
        uint32_t buffer_len = buf_array->buf_len;
        uint8_t* addr = (uint8_t*)convert_to_ptr(module, buffer_ptr);

        uint32_t remaining = WAV_SIZE - wav_offset;
        uint32_t copy_len = buffer_len < remaining ? buffer_len : remaining;

        memcpy(addr, _binary_rickroll_wav_start + wav_offset, copy_len);

        buf_array += 1;
        num_buffers--;
        total_bytes_read += copy_len;
        wav_offset += copy_len;
    }
    int32_t* retptr = (int32_t*)convert_to_ptr(module, retptr0);
    *retptr = total_bytes_read;
    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'fd_readdir' */
u32 w2c_wasi__snapshot__preview1_fd_readdir(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 buf, u32 buf_len, u64 cookie, u32 retptr0) {
    const char msg[] = "fd readdir\n";
    print((const uint8_t*)msg, 0);

    return __WASI_ERRNO_FAULT;
}

/* import: 'wasi_snapshot_preview1' 'fd_seek' */
u32 w2c_wasi__snapshot__preview1_fd_seek(struct w2c_wasi__snapshot__preview1* module, u32 fd, u64 offset, u32 whence, u32 retptr0) {
    const char msg[] = "fd seek\n";
    print((const uint8_t*)msg, 0);

    if (fd != 3) return __WASI_ERRNO_BADF;
    uint64_t new_offset;
    switch(whence) {
        case 0:
            new_offset = offset;
            break;
        case 1:
            new_offset = wav_offset + offset;
            break;
        case 2:
            new_offset = WAV_SIZE + offset;
            break;
        default:
            return __WASI_ERRNO_FAULT;
    }
    if (new_offset > WAV_SIZE) return __WASI_ERRNO_FAULT;
    wav_offset = (uint32_t)new_offset;
    uint32_t* retptr = (uint32_t*)convert_to_ptr(module, retptr0);
    *retptr = wav_offset;
    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'fd_write' */
u32 w2c_wasi__snapshot__preview1_fd_write(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 iovs, u32 iovs_len, u32 retptr0) {
    const char msg[] = "fd write\n";
    print((const uint8_t*)msg, 0);

    if (fd != 1 && fd != 2) {
        return __WASI_ERRNO_FAULT;
    } else if (fd == 2) {
        uint64_t num_buffers = iovs_len;
        uint32_t bytes_written = 0;
        __wasi_iovec_t* buf_array = (__wasi_iovec_t*)convert_to_ptr(module, iovs);
        while (num_buffers > 0) {
            u32 buf_ptr = buf_array -> buf;
            u64 len = buf_array -> buf_len;
            uint8_t* addr = (uint8_t*)convert_to_ptr(module, buf_ptr);
            buf_array += 1;
            num_buffers--;
            bytes_written += len;
        }
        uint32_t* retptr = (uint32_t*)convert_to_ptr(module, retptr0);
        *retptr = bytes_written;
        return __WASI_ERRNO_SUCCESS;
    }
    uint64_t num_buffers = iovs_len;
    uint32_t bytes_written = 0;
    __wasi_iovec_t* buf_array = (__wasi_iovec_t*)convert_to_ptr(module, iovs);
    while (num_buffers > 0) {
        u32 buf_ptr = buf_array -> buf;
        u64 len = buf_array -> buf_len;
        uint8_t* addr = (uint8_t*)convert_to_ptr(module, buf_ptr);
        print(addr, len);
        buf_array += 1;
        num_buffers--;
        bytes_written += len;
    }
    uint32_t* retptr = (uint32_t*)convert_to_ptr(module, retptr0);
    *retptr = bytes_written;
    return __WASI_ERRNO_SUCCESS;
}

/* import: 'wasi_snapshot_preview1' 'path_create_directory' */
u32 w2c_wasi__snapshot__preview1_path_create_directory(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 path, u32 path_len) {
    const char msg[] = "path create directory\n";
    print((const uint8_t*)msg, 0);

    return 0;
}

/* import: 'wasi_snapshot_preview1' 'path_filestat_get' */
u32 w2c_wasi__snapshot__preview1_path_filestat_get(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 flags, u32 path, u32 path_len, u32 retptr0) {
    const char msg[] = "path filestat get\n";
    print((const uint8_t*)msg, 0);

    return __WASI_ERRNO_FAULT;
}

/* import: 'wasi_snapshot_preview1' 'path_open' */
u32 w2c_wasi__snapshot__preview1_path_open(struct w2c_wasi__snapshot__preview1* module, u32 dirfd, u32 dirflags, u32 path, u32 path_len, u32 oflags, u64 fs_rights_base, u64 fs_rights_inheriting, u32 fdflags, u32 retptr0) {
    const char msg[] = "path open\n";
    print((const uint8_t*)msg, 0);

    char *path_buf = (char *)convert_to_ptr(module, path);
    uint32_t *retptr = (uint32_t *)convert_to_ptr(module, retptr0);
    if (memcmp(path_buf, "rickroll.wav", path_len) == 0) {
        *retptr = 4;
        wav_offset = 0;
        return __WASI_ERRNO_SUCCESS;
    }
    *retptr = 5;
    return __WASI_ERRNO_FAULT;
}

/* import: 'wasi_snapshot_preview1' 'path_remove_directory' */
u32 w2c_wasi__snapshot__preview1_path_remove_directory(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 path, u32 path_len) {
    const char msg[] = "path remove directory\n";
    print((const uint8_t*)msg, 0);

    return 0;
}

/* import: 'wasi_snapshot_preview1' 'path_rename' */
u32 w2c_wasi__snapshot__preview1_path_rename(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 old_path, u32 old_path_len, u32 new_fd, u32 new_path, u32 new_path_len) {
    const char msg[] = "path rename\n";
    print((const uint8_t*)msg, 0);

    return 0;
}

/* import: 'wasi_snapshot_preview1' 'path_unlink_file' */
u32 w2c_wasi__snapshot__preview1_path_unlink_file(struct w2c_wasi__snapshot__preview1* module, u32 fd, u32 path, u32 path_len) {
    const char msg[] = "path unlink file\n";
    print((const uint8_t*)msg, 0);

    return 0;
}

/* import: 'wasi_snapshot_preview1' 'poll_oneoff' */
u32 w2c_wasi__snapshot__preview1_poll_oneoff(struct w2c_wasi__snapshot__preview1* module, u32 in, u32 out, u32 nsubscriptions, u32 retptr0) {
    const char msg[] = "poll oneoff\n";
    print((const uint8_t*)msg, 0);

    return 0;
}

/* import: 'wasi_snapshot_preview1' 'proc_exit' */
void w2c_wasi__snapshot__preview1_proc_exit(struct w2c_wasi__snapshot__preview1* module, u32 rvalue) { 
    const char msg[] = "proc exit\n";
    print((const uint8_t*)msg, 0);
}
