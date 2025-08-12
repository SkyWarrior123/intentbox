# IntentBox – Local Intent Submission & Viewer API

A minimal RESTful API in Rust for submitting and viewing **token trade intents** for crypto tokens. 
This is a backend-only simulation – it doesn't interact with Ethereum or real tokens.

---

## 🚀 Features

- Submit trade intents (e.g., “I want to trade 1 ETH for 2000 DAI”)
- View all open intents via HTTP GET
- In-memory store (blazingly fast and simple)
- Built with `axum`, `tokio`, and `serde`

---

## 📦 Tech Stack

| Component     | Description               |
|---------------|---------------------------|
| [`axum`](https://docs.rs/axum)        | Web server framework |
| `tokio`       | Async runtime             |
| `serde`       | JSON serialization        |
| `uuid`        | Unique ID generation      |

---

## 📚 API Reference

### ➕ `POST /intents`

Creates a new intent.

#### Request Body

```json
{
  "user": "0xabc...",
  "sell_token": "ETH",
  "buy_token": "DAI",
  "sell_amount": "1.0",
  "min_buy_amount": "2000.0"
}

Response

{
  "id": "3f4d99e0-21a1-44aa-8f2e-36ed5cf1c42c",
  "user": "0xabc...",
  "sell_token": "ETH",
  "buy_token": "DAI",
  "sell_amount": "1.0",
  "min_buy_amount": "2000.0"
}

📄 GET /intents

Fetches the list of all submitted trade intents.
Response

[
  {
    "id": "3f4d99e0-21a1-44aa-8f2e-36ed5cf1c42c",
    "user": "0xabc...",
    "sell_token": "ETH",
    "buy_token": "DAI",
    "sell_amount": "1.0",
    "min_buy_amount": "2000.0"
  },
  {
    "id": "e1a0c264-7923-4e27-8e11-245b4d0d197c",
    "user": "0x1234567890abcdef",
    "sell_token": "USDC",
    "buy_token": "wBTC",
    "sell_amount": "30000.0",
    "min_buy_amount": "0.65"
  }
]

🛠️ Getting Started
1. Clone the repository

git clone https://github.com/SkyWarrior123/intentbox.git
cd intentbox

2. Run the server

cargo run

3. Test the endpoints

curl -X POST http://localhost:8080/intents \
  -H "Content-Type: application/json" \
  -d '{
    "user": "0xabc...",
    "sell_token": "ETH",
    "buy_token": "DAI",
    "sell_amount": "1.0",
    "min_buy_amount": "2000.0"
  }'

4. List all intents
```bash
curl http://localhost:8080/intents
```