problem code:
	```
	// () -> mpsc::Reciever
	let (tx, rx) = mpsc::channel();
	rx
	```

what caused a problem:
	-- mpsc::channelはすべての送信者がドロップされたら受信者が終了する仕組み(GOで言うところのClose(chan))
	-- 送信者のライフタイムを明示的に管理しないとテッドロックするため、不要になったtxは明示的にdropする必要がある
