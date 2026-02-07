echo "SPAN\n4\ntrace_id:trace-1\nspan_id:span-1\nstart:1700000000\nend:1700000100" | nc localhost 3000
echo "SPAN\n5\ntrace_id:trace-1\nspan_id:span-2\nparent_id:span-1\nstart:1700000010\nend:1700000080" | nc localhost 3000
echo "SPAN\n5\ntrace_id:trace-1\nspan_id:span-3\nparent_id:span-1\nstart:1700000011\nend:1700000089" | nc localhost 3000
echo "SPAN\n5\ntrace_id:trace-1\nspan_id:span-4\nparent_id:span-2\nstart:1700000090\nend:1700000100" | nc localhost 3000
echo "SPAN\n5\ntrace_id:trace-1\nspan_id:span-5\nparent_id:span-4\nstart:1700000100\nend:1700000100" | nc localhost 3000
echo "SPAN\n5\ntrace_id:trace-1\nspan_id:span-6\nparent_id:span-2\nstart:1700000012\nend:1700000080" | nc localhost 3000
