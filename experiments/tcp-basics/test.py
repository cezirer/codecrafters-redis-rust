import socket

s = socket.create_connection(("127.0.0.1", 6381))
s.sendall(b"nihawdyfucku\n")
print(s.recv(1024))