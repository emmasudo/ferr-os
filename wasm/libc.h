#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>

// math.h

bool isnan(double x);

double floor(double x);

float floorf(float x);

double ceil(double x);

float ceilf(float x);

double trunc(double x);

float truncf(float x);

double nearbyint(double x);

float nearbyintf(float x);

double fabs(double x);

float fabsf(float x);

double sqrt(double x);

float sqrtf(float x);

float get_nan_f(void);

bool signbit(double x);

double copysign(double x, double y);

float copysignf(float x, float y);

float get_inf_f(void);

/* ------------------------------------ */

// string.h

void* memset(void* dest, int ch, size_t count);

int memcmp(const void *a, const void *b, size_t n);

void *memmove(void *dest, const void *src, size_t n);

void *memcpy(void *dest, const void *src, size_t n);

size_t strlen(const char* s);

/* ------------------------------------- */

// Ferr-OS functions

extern void* kmalloc(uint32_t n);

extern void print(const uint8_t *s, uint32_t len);

extern void restart(void);

extern void print_int(uint32_t n);


/*---------------------------------------*/

//lib gcc

void 	__assert_func (const char *file, int line, const char *func, const char *failedexpr);

int __popcountsi2 (int a);

int __popcountdi2 (long a); 
