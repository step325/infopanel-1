/* kernel32 for ScsiPanelDevice.cs on Linux: every IOCTL goes to a C# handler. */
#include <fcntl.h>
#include <stdint.h>

typedef int (*handler_t)(uint32_t code, void *buffer, uint32_t size);
static handler_t handler;

void oracle_set_handler(handler_t h) { handler = h; }

/* A real descriptor, so that closing the SafeFileHandle harms nothing. */
intptr_t CreateFile(const char *name, uint32_t access, uint32_t share, void *security,
                    uint32_t disposition, uint32_t flags, void *template_file)
{
    return open("/dev/null", O_RDWR);
}

int DeviceIoControl(void *device, uint32_t code, void *in, uint32_t in_size, void *out,
                    uint32_t out_size, uint32_t *returned, void *overlapped)
{
    return handler(code, in, in_size);
}
