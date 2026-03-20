void *memset( void *dest, int ch, int count ) {
    char* dst = (char*)(dest);
    for (int i = 0; i < count; i++) {
         dst[i] = ch;
    }
    return dest;
}

int main() {
    char buffer[50];
    
    //printf("hello\n");
    // Initialize the entire buffer with zeros using memset
    // Arguments are: destination pointer, value (converted to unsigned char), number of bytes
    memset(buffer, 1, sizeof(buffer));

    //printf("Buffer contents (as integers): ");
    // Print the buffer contents to verify initialization
    int res = 0;
    for (int i = 0; i < sizeof(buffer); i++) {
        if (buffer[i] != 1) {
            res = 1;
        }
    }
    return res;
}
