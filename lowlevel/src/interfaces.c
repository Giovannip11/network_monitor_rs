#include "../include/netcore.h"

#include <stdio.h>
#include <string.h>
#include <ifaddrs.h>
#include <net/if.h>
#include <sys/types.h>
#include <sys/socket.h>
#include <sys/ioctl.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include <unistd.h>

/* Picks the interface carrying the default route by reading /proc/net/route:
 * a routing table entry whose destination is 0.0.0.0. Avoids spawning any
 * external process (no "ip route" exec). */
static int default_route_iface_name(char *out_name, size_t out_len) {
    FILE *f = fopen("/proc/net/route", "r");
    if (!f) {
        return -1;
    }

    char line[256];
    /* skip header line */
    if (!fgets(line, sizeof(line), f)) {
        fclose(f);
        return -1;
    }

    int found = -1;
    while (fgets(line, sizeof(line), f)) {
        char iface[IFNAMSIZ];
        unsigned long destination;
        unsigned long flags;

        /* Columns: Iface Destination Gateway Flags ... */
        if (sscanf(line, "%15s %lx %*x %lx", iface, &destination, &flags) < 3) {
            continue;
        }

        const unsigned RTF_UP_FLAG = 0x0001;
        if (destination == 0 && (flags & RTF_UP_FLAG)) {
            snprintf(out_name, out_len, "%s", iface);
            found = 0;
            break;
        }
    }

    fclose(f);
    return found;
}

static int mask_to_prefix_len(struct sockaddr *netmask) {
    if (!netmask || netmask->sa_family != AF_INET) {
        return -1;
    }
    /* Popcount of the netmask bits; invariant to byte order. */
    unsigned int mask = ((struct sockaddr_in *)netmask)->sin_addr.s_addr;
    int prefix = 0;
    while (mask) {
        prefix += mask & 1;
        mask >>= 1;
    }
    return prefix;
}

int netcore_default_interface(netcore_iface_t *out) {
    if (!out) {
        return -1;
    }
    memset(out, 0, sizeof(*out));

    char iface_name[IFNAMSIZ];
    if (default_route_iface_name(iface_name, sizeof(iface_name)) != 0) {
        return -1;
    }

    struct ifaddrs *addrs;
    if (getifaddrs(&addrs) != 0) {
        return -1;
    }

    int ok = -1;
    for (struct ifaddrs *a = addrs; a; a = a->ifa_next) {
        if (!a->ifa_addr || a->ifa_addr->sa_family != AF_INET) {
            continue;
        }
        if (strcmp(a->ifa_name, iface_name) != 0) {
            continue;
        }

        struct sockaddr_in *sin = (struct sockaddr_in *)a->ifa_addr;
        inet_ntop(AF_INET, &sin->sin_addr, out->ip, sizeof(out->ip));
        out->prefix_len = mask_to_prefix_len(a->ifa_netmask);
        snprintf(out->name, sizeof(out->name), "%s", iface_name);
        ok = 0;
        break;
    }
    freeifaddrs(addrs);

    if (ok != 0) {
        return -1;
    }

    /* MAC address + ifindex via ioctl on a throwaway UDP socket. */
    int fd = socket(AF_INET, SOCK_DGRAM, 0);
    if (fd < 0) {
        return -1;
    }

    struct ifreq ifr;
    memset(&ifr, 0, sizeof(ifr));
    snprintf(ifr.ifr_name, IFNAMSIZ, "%s", iface_name);

    if (ioctl(fd, SIOCGIFHWADDR, &ifr) == 0) {
        unsigned char *mac = (unsigned char *)ifr.ifr_hwaddr.sa_data;
        snprintf(out->mac, sizeof(out->mac), "%02x:%02x:%02x:%02x:%02x:%02x",
                 mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]);
    }

    if (ioctl(fd, SIOCGIFINDEX, &ifr) == 0) {
        out->ifindex = ifr.ifr_ifindex;
    }

    close(fd);
    return 0;
}
