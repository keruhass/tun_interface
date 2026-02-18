#include <linux/netlink.h>
#include <linux/rtnetlink.h>
#include <net/if.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

#define BUFSIZE 8192

int iface_set_up(const char *ifname) {

  int sock = socket(AF_NETLINK, SOCK_RAW, NETLINK_ROUTE);
  if (sock < 0) {
    perror("socket");
    return -1;
  }

  struct sockaddr_nl addr = {0};
  addr.nl_family = AF_NETLINK;
  addr.nl_pid = getpid();
  addr.nl_groups = 0;

  if (bind(sock, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
    perror("bind");
    return -1;
  }

  char buffer[BUFSIZE];

  struct nlmsghdr *nlh = (struct nlmsghdr *)buffer;
  nlh->nlmsg_len = NLMSG_LENGTH(sizeof(struct ifinfomsg));
  nlh->nlmsg_type = RTM_NEWLINK;
  nlh->nlmsg_flags = NLM_F_REQUEST | NLM_F_ACK;
  nlh->nlmsg_seq = 1;
  nlh->nlmsg_pid = getpid();

  struct ifinfomsg *ifi = NLMSG_DATA(nlh);
  ifi->ifi_family = AF_UNSPEC;
  ifi->ifi_index = if_nametoindex(ifname);
  ifi->ifi_flags = IFF_UP;
  ifi->ifi_change = IFF_UP;

  struct iovec iov = {
      .iov_base = buffer,
      .iov_len = nlh->nlmsg_len,
  };

  struct sockaddr_nl kernel = {0};
  kernel.nl_family = AF_NETLINK;

  struct msghdr msg = {
      .msg_name = &kernel,
      .msg_namelen = sizeof(kernel),
      .msg_iov = &iov,
      .msg_iovlen = 1,
  };

  if (sendmsg(sock, &msg, 0) < 0) {
    perror("send msg");
    return -1;
  }

  int sock_msg_len = recv(sock, buffer, sizeof(buffer), 0);

  for (nlh = (struct nlmsghdr *)buffer; NLMSG_OK(nlh, sock_msg_len);
       NLMSG_NEXT(nlh, sock_msg_len)) {

    if (nlh->nlmsg_type == NLMSG_ERROR) {
      struct nlmsgerr *err = NLMSG_DATA(nlh);

      if (err->error == 0) {
        printf("Success\n");
      } else {
        printf("Error: %s\n", strerror(-err->error));
      }

      break;
    }
  }

  return 0;
}
