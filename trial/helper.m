#include "common.h"
#include <dlfcn.h>
#include <mach/mach_time.h>
#include <objc/message.h>
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <sys/un.h>

static int kept[64];
static enum kind kinds[64];
static uint64_t count = 0;

static const char *read_clock(void) {
    static char text[200];
    if (!dlopen("/System/Library/PrivateFrameworks/TimeSync.framework/TimeSync", RTLD_NOW)) return "TimeSync does not load";
    uint64_t wait = 2000000000;
    Class manager = NSClassFromString(@"TSgPTPManager"), clocks = NSClassFromString(@"TSClockManager");
    SEL first = NSSelectorFromString(@"sharedgPTPManagerSyncWithTimeout:"), second = NSSelectorFromString(@"sharedClockManagerSyncWithTimeout:");
    if (![manager respondsToSelector:first] || ![clocks respondsToSelector:second]) return "TimeSync has other methods here";
    id gptp = ((id (*)(id, SEL, uint64_t))objc_msgSend)(manager, first, wait);
    if (!gptp) return "TimeSync loads, and gives no manager";
    uint64_t name = ((uint64_t (*)(id, SEL))objc_msgSend)(gptp, NSSelectorFromString(@"avbPTPInstance0ClockIdentifier"));
    if (!name) return "TimeSync answers, and AVB is on for no port";
    id all = ((id (*)(id, SEL, uint64_t))objc_msgSend)(clocks, second, wait);
    id clock = ((id (*)(id, SEL, uint64_t))objc_msgSend)(all, NSSelectorFromString(@"clockWithClockIdentifier:"), name);
    if (!clock) return "TimeSync gives no clock";
    int state = ((int (*)(id, SEL))objc_msgSend)(clock, NSSelectorFromString(@"lockState"));
    snprintf(text, sizeof text, "TimeSync gives a clock, lock state %d (2 is locked)", state);
    return text;
}

static void answer(xpc_connection_t peer, xpc_object_t message) {
    const char *what = xpc_dictionary_get_string(message, "ask");
    const char *port = xpc_dictionary_get_string(message, "port");
    uint64_t number = xpc_dictionary_get_uint64(message, "number"), kind = xpc_dictionary_get_uint64(message, "kind");
    size_t size = 0;
    const uint8_t *to = xpc_dictionary_get_data(message, "to", &size);
    xpc_object_t reply = xpc_dictionary_create_reply(message);
    if (!what || !reply) return;
    if (to && size != 6) to = NULL;
    errno = 0;
    if (!strcmp(what, "hello")) {
        xpc_dictionary_set_int64(reply, "version", 1);
        xpc_dictionary_set_int64(reply, "process", getpid());
        xpc_dictionary_set_int64(reply, "user", getuid());
    } else if (!strcmp(what, "address") && port) {
        char text[32];
        hardware_address(port, text, sizeof text);
        xpc_dictionary_set_string(reply, "address", text);
    } else if (!strcmp(what, "open") && port && kind < KINDS && count < 64) {
        u_int length = 0;
        int fd = open_device(port, (enum kind)kind, to, &length);
        xpc_dictionary_set_int64(reply, "error", fd < 0 ? errno : 0);
        if (fd >= 0) {
            kept[count] = fd;
            kinds[count] = (enum kind)kind;
            xpc_dictionary_set_fd(reply, "device", fd);
            xpc_dictionary_set_uint64(reply, "length", length);
            xpc_dictionary_set_uint64(reply, "number", count++);
        }
    } else if (!strcmp(what, "filter") && number < count) {
        xpc_dictionary_set_int64(reply, "error", set_filter(kept[number], kinds[number], to) ? errno : 0);
    } else if (!strcmp(what, "lost") && number < count) {
        struct bpf_stat stat = {0};
        xpc_dictionary_set_int64(reply, "error", ioctl(kept[number], BIOCGSTATS, &stat) ? errno : 0);
        xpc_dictionary_set_uint64(reply, "received", stat.bs_recv);
        xpc_dictionary_set_uint64(reply, "lost", stat.bs_drop);
    } else if (!strcmp(what, "clock")) {
        xpc_dictionary_set_string(reply, "clock", read_clock());
    } else if (!strcmp(what, "avb") && port) {
        report_avb(port);
    }
    xpc_connection_send_message(peer, reply);
    if (!strcmp(what, "quit")) xpc_connection_send_barrier(peer, ^{ exit(0); });
}

static void give_over_socket(NSString *group, const char *port, const uint8_t *to) {
    NSURL *folder = [NSFileManager.defaultManager containerURLForSecurityApplicationGroupIdentifier:group];
    NSString *path = [folder.path stringByAppendingPathComponent:@"s"];
    struct sockaddr_un address = {.sun_family = AF_UNIX};
    strlcpy(address.sun_path, path.UTF8String ?: "", sizeof address.sun_path);
    unlink(address.sun_path);
    int s = socket(AF_UNIX, SOCK_STREAM, 0);
    errno = 0;
    say("helper: socket in the group's folder", !bind(s, (struct sockaddr *)&address, sizeof address) && !listen(s, 1));
    int peer = accept(s, NULL, NULL);
    u_int length = 0;
    int fd = open_device(port, RECEIVE, to, &length);
    if (fd < 0) {
        printf("  helper: %s\n", strerror(errno));
        return;
    }
    struct iovec io = {&length, sizeof length};
    union { char bytes[CMSG_SPACE(sizeof(int))]; struct cmsghdr header; } control = {0};
    struct msghdr message = {.msg_iov = &io, .msg_iovlen = 1, .msg_control = control.bytes, .msg_controllen = sizeof control.bytes};
    struct cmsghdr *header = CMSG_FIRSTHDR(&message);
    header->cmsg_level = SOL_SOCKET;
    header->cmsg_type = SCM_RIGHTS;
    header->cmsg_len = CMSG_LEN(sizeof fd);
    memcpy(CMSG_DATA(header), &fd, sizeof fd);
    say("helper: hand a device over the socket", sendmsg(peer, &message, 0) > 0);
    sleep(3);
}

int main(int argc, char **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    static const uint8_t stream[6] = {0x91, 0xe0, 0xf0, 0, 0x12, 0x34};
    if (argc > 3 && !strcmp(argv[1], "rate")) {
        u_int ignored, length;
        int out = open_device(argv[2], SEND, NULL, &ignored), in = open_device(argv[3], RECEIVE, stream, &length);
        if (out < 0 || in < 0) return perror("open"), 1;
        for (int i = 0; i < 4; i++) measure_rate(out, in, length, stream, (double[]){0.5, 1, 2, 3}[i], 5);
        return 0;
    }
    if (argc > 3 && !strcmp(argv[1], "socket")) {
        @autoreleasepool { give_over_socket(@(argv[2]), argv[3], stream); }
        return 0;
    }
    const char *requirement = getenv("TRIAL_APP_REQUIREMENT");
    dispatch_queue_t queue = dispatch_queue_create("trial", NULL);
    xpc_connection_t listener = xpc_connection_create_mach_service(argv[1], queue, XPC_CONNECTION_MACH_SERVICE_LISTENER);
    xpc_connection_set_event_handler(listener, ^(xpc_object_t peer) {
        if (xpc_get_type(peer) != XPC_TYPE_CONNECTION) return;
        if (requirement && *requirement && xpc_connection_set_peer_code_signing_requirement(peer, requirement)) {
            xpc_connection_cancel(peer);
            return;
        }
        xpc_connection_set_target_queue(peer, queue);
        xpc_connection_set_event_handler(peer, ^(xpc_object_t event) {
            if (xpc_get_type(event) == XPC_TYPE_DICTIONARY) answer(peer, event);
        });
        xpc_connection_activate(peer);
    });
    xpc_connection_activate(listener);
    dispatch_main();
}
