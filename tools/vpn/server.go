// A VPN server without an adapter, for checks of the tunnel inside BoltTorrent against the real thing:
// WireGuard's or AmneziaWG's own code (tools/vpn/check.sh builds it with each). Behind it: a name server that
// answers nothing (53), an echo (7), one that takes and says how much (8) and one that gives 200 MB (9).
package main

import (
	"encoding/binary"
	"io"
	"log"
	"net"
	"net/netip"
	"os"

	"IMPORT/conn"
	"IMPORT/device"
	"IMPORT/tun/netstack"
)

func serve(t *netstack.Net, port int, f func(net.Conn)) {
	l, err := t.ListenTCP(&net.TCPAddr{Port: port})
	if err != nil {
		log.Fatal(err)
	}
	go func() {
		for {
			c, err := l.Accept()
			if err != nil {
				return
			}
			go func() { f(c); c.Close() }()
		}
	}()
}

func main() {
	setup, err := io.ReadAll(os.Stdin)
	if err != nil {
		log.Fatal(err)
	}
	tun, t, err := netstack.CreateNetTUN([]netip.Addr{netip.MustParseAddr("10.9.0.1")}, nil, 1400)
	if err != nil {
		log.Fatal(err)
	}
	dev := device.NewDevice(tun, conn.NewDefaultBind(), device.NewLogger(device.LogLevelError, ""))
	if err := dev.IpcSet(string(setup)); err != nil {
		log.Fatal(err)
	}
	if err := dev.Up(); err != nil {
		log.Fatal(err)
	}
	names, err := t.ListenUDP(&net.UDPAddr{Port: 53})
	if err != nil {
		log.Fatal(err)
	}
	go func() {
		b := make([]byte, 1500)
		for {
			n, from, err := names.ReadFrom(b)
			if err != nil {
				return
			}
			b[2] |= 0x80
			names.WriteTo(b[:n], from)
		}
	}()
	serve(t, 7, func(c net.Conn) { io.Copy(c, c) })
	serve(t, 8, func(c net.Conn) {
		n, _ := io.Copy(io.Discard, c)
		binary.Write(c, binary.BigEndian, uint64(n))
	})
	serve(t, 9, func(c net.Conn) {
		b := make([]byte, 1<<16)
		for i := 0; i < 3000; i++ {
			if _, err := c.Write(b); err != nil {
				return
			}
		}
	})
	log.Print("ready")
	select {}
}
