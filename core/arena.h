#ifndef ARENA_H
#define ARENA_H

#include <stddef.h>

// Do I need arena at all? Instead, I can use queue or stack instead

// arena consists of many blocks, like:
// [aaaaa][11][bb][32123]
//
// every block has:
// * capacity - how many items we can put there
// * data - thats clean
// * and offset from start or pointer to the next block
// pointers are clearer and simpler to understand I think, but offset is just cool

typedef struct {
    void* data;
    size_t capacity;
    size_t offset;
} a_block;

typedef struct {
    a_block* begin;
    a_block* end;
    // TODO: function pointers
} a_arena;



#endif
