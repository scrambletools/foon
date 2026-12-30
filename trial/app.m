#include "common.h"
#include <fcntl.h>
#include <net/if.h>
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <sys/un.h>

static const uint8_t stream[6] = {0x91, 0xe0, 0xf0, 0, 0x12, 0x34}, other[6] = {0x91, 0xe0, 0xf0, 0, 0x56, 0x78},
                     discovery[6] = {0x91, 0xe0, 0xf0, 1, 0, 0}, timing[6] = {1, 0x80, 0xc2, 0, 0, 0x0e},
                     reservation[6] = {1, 0x80, 0xc2, 0, 0, 0x0e}, vlans[6] = {1, 0x80, 0xc2, 0, 0, 0x21};
static NSString *service;
static xpc_connection_t helper;

static void connect_helper(void) {
    helper = xpc_connection_create_mach_service(service.UTF8String, NULL, 0);
    const char *requirement = getenv("TRIAL_HELPER_REQUIREMENT");
    if (requirement && *requirement) say("require the helper's signature", !xpc_connection_set_peer_code_signing_requirement(helper, requirement));
    xpc_connection_set_event_handler(helper, ^(xpc_object_t event) {
        if (xpc_get_type(event) == XPC_TYPE_ERROR) printf("  (connection: %s)\n", xpc_dictionary_get_string(event, XPC_ERROR_KEY_DESCRIPTION));
    });
    xpc_connection_activate(helper);
}

static xpc_object_t ask(const char *what, void (^fill)(xpc_object_t)) {
    xpc_object_t message = xpc_dictionary_create(NULL, NULL, 0);
    xpc_dictionary_set_string(message, "ask", what);
    if (fill) fill(message);
    __block xpc_object_t answer = nil;
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    xpc_connection_send_message_with_reply(helper, message, dispatch_get_global_queue(0, 0), ^(xpc_object_t reply) {
        answer = reply;
        dispatch_semaphore_signal(done);
    });
    if (dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 20 * NSEC_PER_SEC))) {
        printf("  %s: no answer in 20 s\n", what);
        return nil;
    }
    if (xpc_get_type(answer) == XPC_TYPE_ERROR) {
        printf("  %s: %s\n", what, xpc_dictionary_get_string(answer, XPC_ERROR_KEY_DESCRIPTION));
        return nil;
    }
    return answer;
}

struct device { int fd; u_int length; uint64_t number; };

static struct device get(const char *name, enum kind kind, const uint8_t *to) {
    struct device device = {-1, 0, 0};
    xpc_object_t answer = ask("open", ^(xpc_object_t message) {
        xpc_dictionary_set_string(message, "port", name);
        xpc_dictionary_set_uint64(message, "kind", kind);
        if (to) xpc_dictionary_set_data(message, "to", to, 6);
    });
    if (!answer) return device;
    device.fd = xpc_dictionary_dup_fd(answer, "device");
    device.length = (u_int)xpc_dictionary_get_uint64(answer, "length");
    device.number = xpc_dictionary_get_uint64(answer, "number");
    printf("  %s on %s: descriptor %s, buffer %u, helper error %lld\n", kind_names[kind], name, device.fd >= 0 ? "came" : "missing", device.length, xpc_dictionary_get_int64(answer, "error"));
    return device;
}

static void send_frame(int fd, const uint8_t *to, uint16_t type, bool tagged, uint8_t subtype) {
    uint8_t frame[64];
    make_frame(frame, sizeof frame, to, type, tagged, subtype, 0);
    if (write(fd, frame, sizeof frame) != sizeof frame) printf("  write: %s\n", strerror(errno));
}

static void expect(const char *what, int got, int wanted) {
    printf("  %-44s %s (%d of %d)\n", what, got == wanted ? "ok" : "WRONG", got, wanted);
}

static void setup_calls(int fd, const char *name) {
    u_int value = 0, on = 1;
    struct bpf_stat stat;
    struct ifreq request = {0};
    strlcpy(request.ifr_name, name, sizeof request.ifr_name);
    errno = 0;
    say("app: BIOCGBLEN, the buffer length", !ioctl(fd, BIOCGBLEN, &value));
    say("app: BIOCGSTATS, the lost frames", !ioctl(fd, BIOCGSTATS, &stat));
    say("app: BIOCSETF, the filter", !set_filter(fd, RECEIVE, other));
    say("app: BIOCSETIF, the port", !ioctl(fd, BIOCSETIF, &request));
    say("app: BIOCPROMISC", !ioctl(fd, BIOCPROMISC));
    say("app: BIOCSSEESENT", !ioctl(fd, BIOCSSEESENT, &on));
    say("app: FIONBIO, no waiting", !ioctl(fd, FIONBIO, &(int){0}));
}

static int over_socket(const char *path, const char *name) {
    struct sockaddr_un address = {.sun_family = AF_UNIX};
    strlcpy(address.sun_path, path, sizeof address.sun_path);
    int s = socket(AF_UNIX, SOCK_STREAM, 0);
    bool in = !connect(s, (struct sockaddr *)&address, sizeof address);
    say("connect to the socket in the group's folder", in);
    if (!in) return -1;
    u_int length = 0;
    struct iovec io = {&length, sizeof length};
    union { char bytes[CMSG_SPACE(sizeof(int))]; struct cmsghdr header; } control = {0};
    struct msghdr message = {.msg_iov = &io, .msg_iovlen = 1, .msg_control = control.bytes, .msg_controllen = sizeof control.bytes};
    ssize_t got = recvmsg(s, &message, 0);
    struct cmsghdr *header = got > 0 ? CMSG_FIRSTHDR(&message) : NULL;
    int fd = -1;
    if (header && header->cmsg_type == SCM_RIGHTS) memcpy(&fd, CMSG_DATA(header), sizeof fd);
    say("a device came over the socket", fd >= 0);
    close(s);
    return fd;
}

static int real_port(NSString *group, const char *port) {
    service = [group stringByAppendingString:@".helper"];
    puts("\n# Apple's AVB framework and Core Audio, from the app");
    report_avb(port);
    puts("\n# The helper over XPC");
    connect_helper();
    xpc_object_t where = ask("address", ^(xpc_object_t message) { xpc_dictionary_set_string(message, "port", port); });
    unsigned int read[6] = {0};
    uint8_t own[6];
    if (!where || sscanf(xpc_dictionary_get_string(where, "address"), "%x:%x:%x:%x:%x:%x", read, read + 1, read + 2, read + 3, read + 4, read + 5) != 6) {
        puts("STOP the helper gives no address");
        return 1;
    }
    for (int i = 0; i < 6; i++) own[i] = read[i];
    struct device control = get(port, CONTROL, NULL), timing_device = get(port, TIMING, NULL), streams = get(port, RECEIVE, NULL);
    struct device devices[] = {control, timing_device, streams};
    const char *names[] = {"Control", "Timing", "Streams"};
    for (int i = 0; i < 3; i++) {
        printf("\n# %s frames on the port, 12 s\n", names[i]);
        struct device device = devices[i];
        if (device.fd < 0) continue;
        watch_port(device.fd, device.length, own, 12);
        xpc_object_t lost = ask("lost", ^(xpc_object_t message) { xpc_dictionary_set_uint64(message, "number", device.number); });
        if (lost) printf("  the helper counts %llu received, %llu lost\n", xpc_dictionary_get_uint64(lost, "received"), xpc_dictionary_get_uint64(lost, "lost"));
    }
    puts("\n# The network clock, from the helper");
    for (int i = 0; i < 3; i++) {
        xpc_object_t time = ask("clock", nil);
        if (time) printf("  %s\n", xpc_dictionary_get_string(time, "clock"));
        sleep(2);
    }
    ask("avb", ^(xpc_object_t message) { xpc_dictionary_set_string(message, "port", port); });
    puts("\nDONE");
    return 0;
}

int main(int argc, char **argv) {
    @autoreleasepool {
        setvbuf(stdout, NULL, _IONBF, 0);
        if (argc == 4 && !strcmp(argv[1], "real")) return real_port(@(argv[2]), argv[3]);
        NSString *group = @(argv[1]);
        const char *a = argv[2], *b = argv[3], *real = argv[4];
        service = [group stringByAppendingString:@".helper"];

        puts("\n# The app alone");
        printf("  home: %s\n", NSHomeDirectory().UTF8String);
        errno = 0;
        say("open /dev/bpf0", open("/dev/bpf0", O_RDWR) >= 0);
        char address[32];
        hardware_address(real, address, sizeof address);
        printf("  address of %s: %s\n", real, address);
        puts("\n# Apple's AVB framework and Core Audio, from the app");
        report_avb(real);

        puts("\n# The helper over XPC");
        connect_helper();
        xpc_object_t hello = ask("hello", nil);
        if (!hello) {
            puts("STOP the helper cannot be reached");
            return 1;
        }
        printf("  helper: version %lld, process %lld, user %lld, its address of %s: ", xpc_dictionary_get_int64(hello, "version"),
               xpc_dictionary_get_int64(hello, "process"), xpc_dictionary_get_int64(hello, "user"), real);
        xpc_object_t where = ask("address", ^(xpc_object_t message) { xpc_dictionary_set_string(message, "port", real); });
        printf("%s\n", where ? xpc_dictionary_get_string(where, "address") : "none");

        puts("\n# Several devices at once");
        struct device out = get(a, SEND, NULL), control = get(b, CONTROL, NULL), near = get(a, CONTROL, NULL),
                      clock = get(b, TIMING, NULL), in = get(b, RECEIVE, stream);
        if (out.fd < 0 || control.fd < 0 || near.fd < 0 || clock.fd < 0 || in.fd < 0) {
            puts("STOP a device is missing");
            return 1;
        }
        puts("\n# Setup calls from the app on a handed-over device");
        struct device spare = get(b, RECEIVE, stream);
        setup_calls(spare.fd, b);
        close(spare.fd);

        puts("\n# Frames");
        send_frame(out.fd, discovery, 0x22f0, false, 0xfa);
        send_frame(out.fd, discovery, 0x22f0, true, 0xfa);
        send_frame(out.fd, reservation, 0x22ea, false, 0);
        send_frame(out.fd, vlans, 0x88f5, false, 0);
        send_frame(out.fd, timing, 0x88f7, false, 0);
        send_frame(out.fd, stream, 0x22f0, true, 2);
        send_frame(out.fd, other, 0x22f0, true, 2);
        expect("control: discovery, plain and tagged", count_frames(control.fd, control.length, discovery, 1), 2);
        send_frame(out.fd, reservation, 0x22ea, false, 0);
        expect("control: MSRP", count_frames(control.fd, control.length, reservation, 1), 1);
        send_frame(out.fd, vlans, 0x88f5, false, 0);
        expect("control: MVRP", count_frames(control.fd, control.length, vlans, 1), 1);
        expect("control on the sending port sees its frames", count_frames(near.fd, near.length, discovery, 1), 2);
        expect("timing: gPTP", count_frames(clock.fd, clock.length, timing, 1), 1);
        expect("receive: only its stream", count_frames(in.fd, in.length, stream, 1), 1);

        puts("\n# Changing the filter after the handover");
        xpc_object_t changed = ask("filter", ^(xpc_object_t message) {
            xpc_dictionary_set_uint64(message, "number", in.number);
            xpc_dictionary_set_data(message, "to", other, 6);
        });
        printf("  helper error %lld\n", changed ? xpc_dictionary_get_int64(changed, "error") : -1);
        send_frame(out.fd, stream, 0x22f0, true, 2);
        send_frame(out.fd, other, 0x22f0, true, 2);
        send_frame(out.fd, other, 0x22f0, true, 2);
        expect("receive: the new stream", count_frames(in.fd, in.length, other, 1), 2);
        ask("filter", ^(xpc_object_t message) {
            xpc_dictionary_set_uint64(message, "number", in.number);
            xpc_dictionary_set_data(message, "to", stream, 6);
        });

        puts("\n# Raw video rates");
        double rates[] = {0.5, 1, 2, 3};
        for (int i = 0; i < 4; i++) {
            measure_rate(out.fd, in.fd, in.length, stream, rates[i], 5);
            xpc_object_t lost = ask("lost", ^(xpc_object_t message) { xpc_dictionary_set_uint64(message, "number", in.number); });
            if (lost) printf("  so far the helper counts %llu received, %llu lost, error %lld\n", xpc_dictionary_get_uint64(lost, "received"),
                             xpc_dictionary_get_uint64(lost, "lost"), xpc_dictionary_get_int64(lost, "error"));
        }

        puts("\n# The network clock and the AVB framework, from the helper");
        xpc_object_t time = ask("clock", nil);
        if (time) printf("  %s\n", xpc_dictionary_get_string(time, "clock"));
        ask("avb", ^(xpc_object_t message) { xpc_dictionary_set_string(message, "port", real); });

        puts("\n# The helper goes away and comes back");
        ask("quit", nil);
        sleep(2);
        send_frame(out.fd, stream, 0x22f0, true, 2);
        expect("devices still work without the helper", count_frames(in.fd, in.length, stream, 1), 1);
        xpc_object_t again = ask("hello", nil);
        if (!again) {
            connect_helper();
            again = ask("hello", nil);
        }
        printf("  the helper is back: %s\n", again && xpc_dictionary_get_int64(again, "process") != xpc_dictionary_get_int64(hello, "process") ? "ok, as a new process" : "no");
        struct device fresh = get(b, RECEIVE, stream);
        if (fresh.fd >= 0) {
            send_frame(out.fd, stream, 0x22f0, true, 2);
            expect("a device from the new helper", count_frames(fresh.fd, fresh.length, stream, 1), 1);
        }

        puts("\n# A plain socket in the group's folder");
        NSURL *folder = [NSFileManager.defaultManager containerURLForSecurityApplicationGroupIdentifier:group];
        printf("  folder: %s\n", folder ? folder.path.UTF8String : "none");
        if (folder) {
            NSString *path = [folder.path stringByAppendingPathComponent:@"s"];
            printf("SOCKET %s\n", path.UTF8String);
            for (int i = 0; i < 20 && ![NSFileManager.defaultManager fileExistsAtPath:path]; i++) usleep(500000);
            int fd = over_socket(path.UTF8String, b);
            if (fd >= 0) {
                send_frame(out.fd, stream, 0x22f0, true, 2);
                expect("the socket's device receives", count_frames(fd, 524288, stream, 1), 1);
            }
        }
        puts("\nDONE");
    }
}
