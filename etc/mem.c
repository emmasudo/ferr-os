void *memset( void *dest, int ch, int count ) {
    char* dst = (char*)(dest);
    for (int i = 0; i < count; i++) {
         dst[i] = ch;
    }
    return dest;
}
