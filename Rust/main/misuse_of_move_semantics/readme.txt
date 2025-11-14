problem code:
	```
	let tasks = urls.iter().map(move |u| {
	                            ^^^^ (1)
		let sem = semaphore.clone();
		let cli = client.clone();
		let btx = tx.clone();

		async move {
			...
		}
	})
	```

what caused a problem:
	-- map(move |u| {...})(cf: (1)) のmoveでクロージャがsemaphore, client, txの所有権を奪うが、mapは複数回実行されるため、2回目以降は変数が存在せず、コンパイルエラー

solution:
	-- 1: 外側でクローン
		```
		for url in urls {
			let sem = semaphore.clone();
			let cli = client.clone();
			let tx = tx.clone();

			...
		}
		```

	-- 2: 内側でクローン
		```
		let sem = semaphore.clone();
		let cli = client.clone();

		urls.iter().for_each(|url| {
			let sem = sem.clone();
			let cli = cli.clone();
		})
		```
