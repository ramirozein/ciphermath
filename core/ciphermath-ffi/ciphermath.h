#include <stddef.h>
#include <stdint.h>

uint8_t *cm_execute(const char *tool, const char *options, const uint8_t *input, size_t len, size_t *size);
void cm_free(uint8_t *data, size_t size);
