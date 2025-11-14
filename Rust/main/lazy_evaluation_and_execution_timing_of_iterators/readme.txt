problem code:
	```
	let tasks = urls.iter().map(|u|{ ... });
	                        ^^^ (1)
	tokio::spawn(async move {
		future::futures::join_all(tasks).await;
		                                 ^^^^^ (2)
	})
	```

what caused a problem:
	今回は特に問題ではなく、ただ遅延評価ということ((1)でのクロージャが実行されず、実行されるのは(2)の部分であること)を覚えておこう
