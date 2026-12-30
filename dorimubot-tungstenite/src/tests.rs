use super::*;
use tokio_tungstenite::{tungstenite::protocol::Role, WebSocketStream};

async fn simulate(
    session: &mut Session,
    ms: u64,
    frames: Vec<Value>,
) -> (Vec<Value>, String, Option<DispatchPayload>) {
    let (a, b) = tokio::io::duplex(8192);
    let client = WebSocketStream::from_raw_socket(a, Role::Client, None).await;
    let mut server = WebSocketStream::from_raw_socket(b, Role::Server, None).await;
    let (tx, mut rx) = mpsc::channel(1);
    for frame in std::iter::once(json!({"op":10,"d":{"heartbeat_interval":ms}})).chain(frames) {
        server.send(Message::Text(frame.to_string())).await.unwrap();
    }
    let err = timeout(
        Duration::from_secs(2),
        serve(client, "test", &tx, session, 1),
    )
    .await
    .unwrap()
    .unwrap_err();
    let mut sent = vec![];
    while let Some(Ok(frame)) = server.next().await {
        sent.push(serde_json::from_slice(&frame.into_data()).unwrap());
    }
    (sent, err.to_string(), rx.try_recv().ok())
}

#[tokio::test]
async fn resume_then_invalid_session() {
    let mut s = Session::default();
    let (sent, _, _) = simulate(
        &mut s,
        30000,
        vec![
            json!({"op":0,"t":"READY","s":42,"d":{"session_id":"abc"}}),
            json!({"op":11}),
            json!({"op":1}),
            json!({"op":7}),
        ],
    )
    .await;
    assert_eq!(sent[0]["op"], 2);
    assert_eq!(sent[1], json!({"op":1,"d":42}));
    let (sent, _, _) = simulate(&mut s, 30000, vec![json!({"op":9})]).await;
    assert_eq!(
        sent[0],
        json!({"op":6,"d":{"token":"QQBot test","session_id":"abc","seq":42}})
    );
    assert_eq!(s.auth("test", 1)["op"], 2);
}

#[tokio::test]
async fn dispatch_updates_sequence() {
    let mut s = Session::default();
    let (sent,_,event)=simulate(&mut s,30000,vec![
        json!({"op":0,"t":"READY","s":1,"d":{"session_id":"abc"}}),
        json!({"op":0,"id":"event","t":"FRIEND_ADD","s":2,"d":{"timestamp":123,"openid":"user"}}),
        json!({"op":1}),json!({"op":7})
    ]).await;
    assert_eq!(sent[0]["d"]["intents"], 1);
    assert_eq!(event.unwrap().id.as_deref(), Some("event"));
    assert_eq!(sent[1]["d"], 2);
}

#[tokio::test]
async fn missed_ack() {
    let (sent, err, _) = simulate(
        &mut Session::default(),
        20,
        vec![json!({"op":0,"t":"READY","s":5,"d":{"session_id":"abc"}})],
    )
    .await;
    assert_eq!(sent[1]["d"], 5);
    assert_eq!(err, "心跳未确认");
}

#[tokio::test]
async fn reject_zero_interval() {
    let (sent, err, _) = simulate(&mut Session::default(), 0, vec![]).await;
    assert!(sent.is_empty());
    assert_eq!(err, "无效心跳间隔");
}
