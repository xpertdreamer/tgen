#ifndef TGEN_BASE_H
#define TGEN_BASE_H

#include <stddef.h>

typedef enum {
    TGEN_VALUE_NONE,
    TGEN_VALUE_STRING,
    TGEN_VALUE_BLOCK,
    TGEN_VALUE_OPERATOR,
} tgen_value_type;

typedef struct {
    tgen_value_type type;

    union {
        const char* string;
        const char* op;

        struct {
            const char* body;
            size_t len;
        } block;
    } data;
} tgen_value;

typedef struct {
    const char* name;

    tgen_value* args;
    size_t args_count;

    tgen_value body;
} tgen_declaration;

#endif
