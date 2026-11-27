/**
 * Prints base64 arguments for the cleanup contract's `clean` (near/cleanup): one line per batch of storage keys,
 * read with the RPC's `view_state`. Each line is borsh `Vec<Vec<u8>>`. Read-only; it signs nothing.
 *
 *   node --experimental-strip-types scripts/desk-cleanup-args.ts <account> [testnet|mainnet] [batch]
 */
const [account, network = 'testnet', batchArg = '100'] = process.argv.slice(2);
if (!account) {
  console.error(
    'usage: node --experimental-strip-types scripts/desk-cleanup-args.ts <account> [testnet|mainnet] [batch]',
  );
  process.exit(1);
}
const rpc = network === 'mainnet' ? 'https://rpc.mainnet.fastnear.com' : 'https://rpc.testnet.fastnear.com';
const response = await fetch(rpc, {
  method: 'POST',
  headers: { 'content-type': 'application/json' },
  body: JSON.stringify({
    jsonrpc: '2.0',
    id: 1,
    method: 'query',
    params: { request_type: 'view_state', finality: 'final', account_id: account, prefix_base64: '' },
  }),
});
const body = (await response.json()) as { result?: { values: { key: string }[] }; error?: unknown };
if (!body.result) throw new Error(JSON.stringify(body.error));
const keys = body.result.values.map((v) => Buffer.from(v.key, 'base64'));
const batch = Number(batchArg);
console.error(
  `${keys.length} keys, ${keys.reduce((n, k) => n + k.length, 0)} key bytes, ${Math.ceil(keys.length / batch)} batches`,
);
for (let i = 0; i < keys.length; i += batch) {
  const part = keys.slice(i, i + batch);
  const parts = [u32(part.length)];
  for (const key of part) parts.push(u32(key.length), key);
  console.log(Buffer.concat(parts).toString('base64'));
}

function u32(n: number): Buffer {
  const b = Buffer.alloc(4);
  b.writeUInt32LE(n);
  return b;
}
