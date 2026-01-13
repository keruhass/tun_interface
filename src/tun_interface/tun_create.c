#include <fcntl.h>
#include <linux/if.h>
#include <linux/if_tun.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <unistd.h>

int tun_create(char *devname) {

  struct ifreq ifr;

  int fd = open("/dev/net/tun", O_RDWR);
  if (fd < 0) {
    perror("open /dev/net/tun");
    return -1;
  }

  memset(&ifr, 0, sizeof(ifr));
  ifr.ifr_flags = IFF_TUN;

  if (*devname) {
    strncpy(ifr.ifr_name, devname, IFNAMSIZ);
  }

  if (ioctl(fd, TUNSETIFF, &ifr) < 0) {
    perror("ioctl TUSETIFF FD");
    close(fd);
    return -1;
  }

  strcpy(devname, ifr.ifr_name);

  return fd;
}
