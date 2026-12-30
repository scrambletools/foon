#include "common.h"
#import <AudioVideoBridging/AudioVideoBridging.h>
#import <CoreAudio/CoreAudio.h>
#include <fcntl.h>
#include <ifaddrs.h>
#include <net/if.h>
#include <net/if_dl.h>
#include <pthread.h>
#include <sys/ioctl.h>
#include <sys/select.h>

const char *const kind_names[KINDS] = {"control", "timing", "receive", "send"};

void say(const char *what, bool ok) {
    int error = errno;
    printf("  %-44s %s\n", what, ok ? "ok" : error ? strerror(error) : "no");
    errno = 0;
}

int set_filter(int fd, enum kind kind, const uint8_t *to) {
    uint32_t high = to ? (uint32_t)to[0] << 24 | to[1] << 16 | to[2] << 8 | to[3] : 0;
    uint32_t low = to ? to[4] << 8 | to[5] : 0;
    struct bpf_insn start[] = {
        BPF_STMT(BPF_LDX + BPF_IMM, 0),
        BPF_STMT(BPF_LD + BPF_H + BPF_ABS, 12),
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, 0x8100, 0, 1),
        BPF_STMT(BPF_LDX + BPF_IMM, 4),
        BPF_STMT(BPF_LD + BPF_H + BPF_IND, 12),
    };
    struct bpf_insn control[] = {
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, 0x22ea, 4, 0),
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, 0x88f5, 3, 0),
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, 0x22f0, 0, 3),
        BPF_STMT(BPF_LD + BPF_B + BPF_IND, 14),
        BPF_JUMP(BPF_JMP + BPF_JGE + BPF_K, 0xfa, 0, 1),
        BPF_STMT(BPF_RET + BPF_K, (u_int)-1),
        BPF_STMT(BPF_RET + BPF_K, 0),
    };
    struct bpf_insn timing[] = {
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, 0x88f7, 0, 1),
        BPF_STMT(BPF_RET + BPF_K, (u_int)-1),
        BPF_STMT(BPF_RET + BPF_K, 0),
    };
    struct bpf_insn receive[] = {
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, 0x22f0, 0, 5),
        BPF_STMT(BPF_LD + BPF_W + BPF_ABS, 0),
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, high, 0, 3),
        BPF_STMT(BPF_LD + BPF_H + BPF_ABS, 4),
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, low, 0, 1),
        BPF_STMT(BPF_RET + BPF_K, (u_int)-1),
        BPF_STMT(BPF_RET + BPF_K, 0),
    };
    struct bpf_insn streams[] = {
        BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, 0x22f0, 0, 3),
        BPF_STMT(BPF_LD + BPF_B + BPF_IND, 14),
        BPF_JUMP(BPF_JMP + BPF_JGE + BPF_K, 0xfa, 1, 0),
        BPF_STMT(BPF_RET + BPF_K, (u_int)-1),
        BPF_STMT(BPF_RET + BPF_K, 0),
    };
    struct bpf_insn nothing[] = {BPF_STMT(BPF_RET + BPF_K, 0)};
    struct bpf_insn program[16];
    u_int count = 0;
    if (kind != SEND) {
        memcpy(program, start, sizeof start);
        count = sizeof start / sizeof *start;
    }
#define ADD(part) memcpy(program + count, part, sizeof part), count += sizeof part / sizeof *part
    switch (kind) {
        case CONTROL: ADD(control); break;
        case TIMING: ADD(timing); break;
        case RECEIVE: if (to) { ADD(receive); } else { ADD(streams); } break;
        default: ADD(nothing); break;
    }
    struct bpf_program filter = {count, program};
    return ioctl(fd, BIOCSETF, &filter);
}

int open_device(const char *name, enum kind kind, const uint8_t *to, u_int *length) {
    int fd = -1;
    for (int i = 0; i < 256 && fd < 0; i++) {
        char path[32];
        snprintf(path, sizeof path, "/dev/bpf%d", i);
        fd = open(path, O_RDWR | O_CLOEXEC);
        if (fd < 0 && errno != EBUSY) return -1;
    }
    if (fd < 0) return -1;
    u_int on = 1, own = kind == CONTROL;
    struct ifreq request = {0};
    strlcpy(request.ifr_name, name, sizeof request.ifr_name);
    *length = kind == RECEIVE ? 524288 : 65536;
    if (ioctl(fd, BIOCSBLEN, length) || ioctl(fd, BIOCSETIF, &request) || ioctl(fd, BIOCSSEESENT, &own) ||
        set_filter(fd, kind, to) || ioctl(fd, BIOCIMMEDIATE, &on) ||
        (kind == SEND ? ioctl(fd, BIOCSHDRCMPLT, &on) : ioctl(fd, BIOCPROMISC)) ||
        ioctl(fd, BIOCFLUSH) || ioctl(fd, BIOCGBLEN, length)) {
        int error = errno;
        close(fd);
        errno = error;
        return -1;
    }
    return fd;
}

size_t make_frame(uint8_t *frame, size_t size, const uint8_t *to, uint16_t type, bool tagged, uint8_t subtype, uint32_t number) {
    static const uint8_t from[6] = {2, 0, 0, 0, 0, 1};
    memset(frame, 0, size);
    memcpy(frame, to, 6);
    memcpy(frame + 6, from, 6);
    size_t at = 12;
    if (tagged) {
        static const uint8_t tag[4] = {0x81, 0, 0x60, 2};
        memcpy(frame + at, tag, 4);
        at += 4;
    }
    frame[at] = type >> 8;
    frame[at + 1] = type & 0xff;
    frame[at + 2] = subtype;
    number = htonl(number);
    memcpy(frame + at + 4, &number, 4);
    return size;
}

static bool readable(int fd, double seconds) {
    fd_set set;
    FD_ZERO(&set);
    FD_SET(fd, &set);
    struct timeval wait = {(time_t)seconds, (suseconds_t)((seconds - (time_t)seconds) * 1e6)};
    return select(fd + 1, &set, NULL, NULL, &wait) > 0;
}

static double now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW) / 1e9; }

typedef void (^each_frame)(const uint8_t *frame, u_int size);

static ssize_t read_frames(int fd, uint8_t *buffer, u_int length, each_frame each) {
    ssize_t got = read(fd, buffer, length);
    for (uint8_t *at = buffer; got > 0 && at < buffer + got;) {
        struct bpf_hdr *header = (struct bpf_hdr *)at;
        each(at + header->bh_hdrlen, header->bh_caplen);
        at += BPF_WORDALIGN(header->bh_hdrlen + header->bh_caplen);
    }
    return got;
}

int count_frames(int fd, u_int length, const uint8_t *to, double seconds) {
    uint8_t *buffer = malloc(length);
    __block int count = 0;
    double end = now() + seconds;
    while (now() < end) {
        if (!readable(fd, end - now() > 0 ? end - now() : 0)) break;
        if (read_frames(fd, buffer, length, ^(const uint8_t *frame, u_int size) {
                if (size >= 14 && !memcmp(frame, to, 6)) count++;
            }) < 0) {
            printf("  read: %s\n", strerror(errno));
            count = -1;
            break;
        }
    }
    free(buffer);
    return count;
}

void watch_port(int fd, u_int length, const uint8_t *own, double seconds) {
    static struct seen { uint8_t to[6], subtype, last; uint16_t type; bool mine; uint64_t count, bytes, gaps; } seen[64];
    uint8_t *buffer = malloc(length);
    __block int kinds = 0;
    double end = now() + seconds;
    while (now() < end) {
        if (!readable(fd, end - now() > 0 ? end - now() : 0)) break;
        if (read_frames(fd, buffer, length, ^(const uint8_t *frame, u_int size) {
                if (size < 22) return;
                int at = frame[12] == 0x81 && !frame[13] ? 16 : 12, i = 0;
                uint16_t type = frame[at] << 8 | frame[at + 1];
                uint8_t subtype = type == 0x22f0 ? frame[at + 2] : 0, number = frame[at + 4];
                bool mine = !memcmp(frame + 6, own, 6);
                for (; i < kinds; i++)
                    if (!memcmp(seen[i].to, frame, 6) && seen[i].type == type && seen[i].subtype == subtype && seen[i].mine == mine) break;
                if (i == 64) return;
                if (i == kinds) {
                    seen[kinds++] = (struct seen){.subtype = subtype, .type = type, .mine = mine, .last = number - 1};
                    memcpy(seen[i].to, frame, 6);
                }
                seen[i].gaps += (uint8_t)(number - seen[i].last - 1);
                seen[i].last = number;
                seen[i].count++;
                seen[i].bytes += size;
            }) < 0) {
            printf("  read: %s\n", strerror(errno));
            break;
        }
    }
    free(buffer);
    if (!kinds) puts("  nothing came");
    for (int i = 0; i < kinds; i++) {
        struct seen *s = &seen[i];
        printf("  to ");
        if (s->to[0] & 1) printf("%02x:%02x:%02x:%02x:%02x:%02x", s->to[0], s->to[1], s->to[2], s->to[3], s->to[4], s->to[5]);
        else printf("one device");
        printf(", type %04x/%02x, from %s: %llu frames, %.1f Mbit/s", s->type, s->subtype, s->mine ? "this Mac" : "others", s->count, s->bytes * 8 / seconds / 1e6);
        if (s->type == 0x22f0 && s->subtype < 0xfa) printf(", %llu missing by number", s->gaps);
        puts("");
    }
}

struct sending { int fd; const uint8_t *to; double gigabits; int seconds; uint32_t sent, refused; double took; };

static void *send_all(void *context) {
    struct sending *job = context;
    uint8_t frame[1500];
    double step = sizeof frame * 8 / (job->gigabits * 1e9), start = now();
    uint32_t total = job->seconds / step;
    for (uint32_t i = 0; i < total; i++) {
        make_frame(frame, sizeof frame, job->to, 0x22f0, true, 2, i);
        while (now() < start + i * step) {}
        if (write(job->fd, frame, sizeof frame) == sizeof frame) job->sent++;
        else job->refused++;
    }
    job->took = now() - start;
    return NULL;
}

void measure_rate(int out, int in, u_int length, const uint8_t *to, double gigabits, int seconds) {
    struct sending job = {out, to, gigabits, seconds, 0, 0, 0};
    uint8_t *buffer = malloc(length);
    __block uint32_t got = 0, order = 0, last = 0;
    pthread_t thread;
    pthread_create(&thread, NULL, send_all, &job);
    double end = now() + seconds * 4 + 1;
    while (now() < end && readable(in, 1)) {
        if (read_frames(in, buffer, length, ^(const uint8_t *frame, u_int size) {
                uint32_t number;
                memcpy(&number, frame + 20, 4);
                number = ntohl(number);
                if (got && number <= last) order++;
                last = number;
                got++;
            }) < 0) {
            printf("  read: %s\n", strerror(errno));
            break;
        }
    }
    pthread_join(thread, NULL);
    free(buffer);
    printf("  asked %.1f Gbit/s, sent %.2f: %u frames sent, %u refused, %u received, %d lost, %u out of order\n",
           gigabits, job.sent * 12000.0 / job.took / 1e9, job.sent, job.refused, got, (int)(job.sent - got), order);
}

void hardware_address(const char *name, char *text, size_t size) {
    struct ifaddrs *all = NULL;
    snprintf(text, size, "none");
    getifaddrs(&all);
    for (struct ifaddrs *one = all; one; one = one->ifa_next) {
        if (!one->ifa_addr || one->ifa_addr->sa_family != AF_LINK || strcmp(one->ifa_name, name)) continue;
        struct sockaddr_dl *link = (struct sockaddr_dl *)one->ifa_addr;
        const uint8_t *a = (const uint8_t *)LLADDR(link);
        if (link->sdl_alen == 6) snprintf(text, size, "%02x:%02x:%02x:%02x:%02x:%02x", a[0], a[1], a[2], a[3], a[4], a[5]);
    }
    freeifaddrs(all);
}

@interface Found : NSObject <AVB17221EntityDiscoveryDelegate>
@property (strong) NSMutableArray<AVB17221Entity *> *entities;
@end

@implementation Found
- (void)didAddRemoteEntity:(AVB17221Entity *)entity on17221EntityDiscovery:(AVB17221EntityDiscovery *)discovery {
    @synchronized(self) { [self.entities addObject:entity]; }
}
- (void)didRemoveRemoteEntity:(AVB17221Entity *)entity on17221EntityDiscovery:(AVB17221EntityDiscovery *)discovery {}
- (void)didRediscoverRemoteEntity:(AVB17221Entity *)entity on17221EntityDiscovery:(AVB17221EntityDiscovery *)discovery {}
- (void)didUpdateRemoteEntity:(AVB17221Entity *)entity changedProperties:(AVB17221EntityPropertyChanged)changed on17221EntityDiscovery:(AVB17221EntityDiscovery *)discovery {}
- (void)didAddLocalEntity:(AVB17221Entity *)entity on17221EntityDiscovery:(AVB17221EntityDiscovery *)discovery {
    @synchronized(self) { [self.entities addObject:entity]; }
}
- (void)didRemoveLocalEntity:(AVB17221Entity *)entity on17221EntityDiscovery:(AVB17221EntityDiscovery *)discovery {}
- (void)didRediscoverLocalEntity:(AVB17221Entity *)entity on17221EntityDiscovery:(AVB17221EntityDiscovery *)discovery {}
- (void)didUpdateLocalEntity:(AVB17221Entity *)entity changedProperties:(AVB17221EntityPropertyChanged)changed on17221EntityDiscovery:(AVB17221EntityDiscovery *)discovery {}
@end

static void report_audio(void) {
    AudioObjectPropertyAddress list = {kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain};
    UInt32 size = 0;
    OSStatus status = AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &list, 0, NULL, &size);
    AudioObjectID devices[64];
    size = MIN(size, (UInt32)sizeof devices);
    if (!status) status = AudioObjectGetPropertyData(kAudioObjectSystemObject, &list, 0, NULL, &size, devices);
    int avb = 0;
    for (UInt32 i = 0; !status && i < size / sizeof *devices; i++) {
        AudioObjectPropertyAddress ask = {kAudioDevicePropertyTransportType, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain};
        UInt32 transport = 0, length = sizeof transport;
        if (!AudioObjectGetPropertyData(devices[i], &ask, 0, NULL, &length, &transport) && transport == kAudioDeviceTransportTypeAVB) avb++;
    }
    printf("  Core Audio: status %d, %lu devices, %d AVB\n", (int)status, status ? 0 : size / sizeof *devices, avb);
}

void report_avb(const char *name) {
    @autoreleasepool {
        NSString *port = @(name);
        NSArray *ports = [AVBInterface supportedInterfaces];
        printf("  ports AVB supports: %s\n", ports ? [[ports componentsJoinedByString:@" "] UTF8String] : "none given");
        printf("  %s: capable %d, AVB on %d\n", name, [AVBInterface isAVBCapableInterfaceNamed:port], [AVBInterface isAVBEnabledOnInterfaceNamed:port]);
        uint64_t own = [AVBInterface myEntityID];
        printf("  this Mac's entity ID is %s\n", own ? "given" : "zero");
        AVBMACAddress *address = [AVBInterface macAddressForInterfaceNamed:port];
        printf("  the framework's address of %s: %s\n", name, address ? [address.stringRepresentation UTF8String] : "none");
        report_audio();

        AVBEthernetInterface *interface = [[AVBEthernetInterface alloc] initWithInterfaceName:port];
        say("make the AVB interface", interface != nil);
        AVB17221EntityDiscovery *discovery = interface.entityDiscovery;
        say("entity discovery", discovery != nil);
        say("AECP", interface.aecp != nil);
        say("ACMP", interface.acmp != nil);
        if (!discovery) return;
        Found *found = [Found new];
        found.entities = [NSMutableArray array];
        discovery.discoveryDelegate = found;
        [discovery primeIterators];
        say("ask for entities", [discovery discoverEntities]);
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:3]];
        NSArray<AVB17221Entity *> *entities;
        @synchronized(found) { entities = [found.entities copy]; }
        printf("  entities seen: %lu\n", entities.count);
        for (AVB17221Entity *entity in entities) {
            AVB17221AECPAEMMessage *command = [AVB17221AECPAEMMessage commandMessage];
            command.commandType = AVB17221AEMCommandTypeReadDescriptor;
            command.targetEntityID = entity.entityID;
            command.controllerEntityID = own;
            command.commandSpecificData = [NSMutableData dataWithLength:8];
            dispatch_semaphore_t done = dispatch_semaphore_create(0);
            BOOL sent = [interface.aecp sendCommand:command toMACAddress:entity.macAddresses.firstObject completionHandler:^(NSError *error, AVB17221AECPMessage *answer) {
                printf("  %s entity answers: %s\n", entity.isLocalEntity ? "this Mac's" : "another", error ? [error.description UTF8String] : "ok");
                dispatch_semaphore_signal(done);
            }];
            say("send it READ_DESCRIPTOR", sent);
            if (sent && dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 5 * NSEC_PER_SEC))) puts("  no answer in 5 s");
        }
    }
}
