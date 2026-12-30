#import <Foundation/Foundation.h>
#include <net/bpf.h>
#include <xpc/xpc.h>

enum kind { CONTROL, TIMING, RECEIVE, SEND, KINDS };
extern const char *const kind_names[KINDS];

void say(const char *what, bool ok);
int open_device(const char *name, enum kind kind, const uint8_t *to, u_int *length);
int set_filter(int fd, enum kind kind, const uint8_t *to);
size_t make_frame(uint8_t *frame, size_t size, const uint8_t *to, uint16_t type, bool tagged, uint8_t subtype, uint32_t number);
int count_frames(int fd, u_int length, const uint8_t *to, double seconds);
void measure_rate(int out, int in, u_int length, const uint8_t *to, double gigabits, int seconds);
void hardware_address(const char *name, char *text, size_t size);
void watch_port(int fd, u_int length, const uint8_t *own, double seconds);
void report_avb(const char *name);
