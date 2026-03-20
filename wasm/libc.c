#include "libc.h"

//math.h

bool isnan(double x) { return x != x; }

double floor(double x) {
    int64_t truncated = (int64_t)x; 
    if (x < 0.0 && (double)truncated != x) {
        truncated--;
    }
    return (double)truncated;
}

float floorf(float x) {
    int32_t truncated = (int32_t)x;
    if (x < 0.0 && (float)truncated != x) {
        truncated--;
    }
    return (float)truncated;
}

double ceil(double x) {
    int64_t truncated = (int64_t)x;
    if (x > 0.0 && (double)truncated != x) {
        truncated++;
    }
    return (double)truncated;
}

float ceilf(float x) {
    int32_t truncated = (int32_t)x;
    if (x > 0.0 && (float)truncated != x) {
        truncated++;
    }
    return (float)truncated;
}

double trunc(double x) {
    return (double)(int64_t)x;
}

float truncf(float x) {
    return (float)(int32_t)x;
}

double nearbyint(double x) {
    double abs_x = x < 0 ? -x : x;
    double int_part = (double)(int64_t)abs_x;
    double frac_part = abs_x - int_part;
    //round up if greater than or equal to 0.5
    if (frac_part >= 0.5) {
        int_part += 1.0;
    }
    return x < 0 ? -int_part : int_part;
}

float nearbyintf(float x) {
    float abs_x = x < 0 ? -x : x;
    float int_part = (float)(int32_t)abs_x;
    float frac_part = abs_x - int_part;
    //round up if greater than or equal to 0.5
    if (frac_part >= 0.5) {
        int_part += 1.0;
    }
    return x < 0 ? -int_part : int_part;
}

double fabs(double x) {
    return x < 0 ? -x : x;
}

float fabsf(float x) {
    return x < 0 ? -x : x;
}

double sqrt(double x) {
    if (x <= 0.0) return 0.0;
    
    double guess = x * 0.5;
    const double EPS = 1e-12;

    for (int i = 0; i < 20; i++) {
        double next = 0.5 * (guess + x / guess);
        if (fabs(next - guess) < EPS) break;
        guess = next;
    }
    return guess;
}

float sqrtf(float x) {
    if (x <= 0.0f) return 0.0f;
    float guess = x * 0.5f;
    const float EPS = 1e-6f;
    for (int i = 0; i < 20; i++) {
        float next = 0.5f * (guess + x / guess);
        if (fabsf(next - guess) < EPS) break;
        guess = next;
    }
    return guess;
}

float get_nan_f(void) {
    union { uint32_t u; float f; } nan_union = {0x7FC00000};
    return nan_union.f;
}

bool signbit(double x) {
    union {
        double d;
        uint64_t u;
    } uni = { x };
    return (uni.u >> 63) != 0;
}

double copysign(double x, double y) {
    union { double d; uint64_t u; } ux = { x };
    union { double d; uint64_t u; } uy = { y };
    
    // Clear the sign bit of x, then set it to the sign bit of y
    ux.u = (ux.u & 0x7FFFFFFFFFFFFFFF) | (uy.u & 0x8000000000000000);
    return ux.d;
}

float copysignf(float x, float y) {
    union { float f; uint32_t u; } ux = { x };
    union { float f; uint32_t u; } uy = { y };
    
    // Clear the sign bit of x, then set it to the sign bit of y
    ux.u = (ux.u & 0x7FFFFFFF) | (uy.u & 0x80000000);
    return ux.f;
}

float get_inf_f(void) {
    union { uint32_t u; float f; } u = { 0x7F800000 }; // +inf
    return u.f;
}

/* ------------------------------------------- */
// string.h

void* memset(void* dest, int ch, size_t count) {
    char* dst = (char*)(dest);
    for (int i = 0; i < count; i++) {
         dst[i] = ch;
    }
    return dest;
}

int memcmp(const void *a, const void *b, size_t n) {
    const unsigned char *p1 = (const unsigned char *)a;
    const unsigned char *p2 = (const unsigned char *)b;
    for (size_t i = 0; i < n; i++) {
        if (p1[i] != p2[i]) {
            return (int)p1[i] - (int)p2[i];
        }
    }
    return 0;
}

void *memmove(void *dest, const void *src, size_t n) {
    unsigned char *d = (unsigned char *)dest;
    const unsigned char *s = (const unsigned char *)src;
    if (d == s || n == 0) return dest;
    if (d < s) {
        // Copy forward
        for (size_t i = 0; i < n; i++) {
            d[i] = s[i];
        }
    } else {
        // Copy backward (important for overlap)
        for (size_t i = n; i > 0; i--) {
            d[i - 1] = s[i - 1];
        }
    }
    return dest;
}

void *memcpy(void *dest, const void *src, size_t n) {
    unsigned char *d = (unsigned char *)dest;
    const unsigned char *s = (const unsigned char *)src;
    for (size_t i = 0; i < n; i++) {
        d[i] = s[i];
    }
    return dest;
}

size_t strlen(const char* s) {
    size_t len = 0;
    while (s[len] != '\0') {
        len++;
    }
    return len;
}

/*-----------------------------------------*/
// libgcc
void 	__assert_func (const char *file, int line, const char *func, const char *failedexpr) {}

int __popcountsi2 (int a) {
    int count = 0;
    while (a > 0) {
        a &= (a - 1);
        count++;
    }
    return count;
}

int __popcountdi2 (long a) {
    int count = 0;
    while (a > 0) {
        a &= (a - 1);
        count++;
    }
    return count;
}
