"""
ML Sidecar — FastAPI service providing NLP endpoints for the Rust analytics service.
Set ML_ENDPOINT=http://<host>:8000 in the analytics service environment.
"""
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from sentence_transformers import SentenceTransformer
from transformers import pipeline
from typing import Optional
import numpy as np

app = FastAPI(title="B2B SaaS ML Sidecar", version="1.0.0")

# Models loaded once at startup
embedder = SentenceTransformer("all-MiniLM-L6-v2")  # 384-dim embeddings
sentiment_pipe = pipeline(
    "sentiment-analysis",
    model="distilbert-base-uncased-finetuned-sst-2-english"
)


class EmbedRequest(BaseModel):
    text: str
    model: Optional[str] = "all-MiniLM-L6-v2"

class SentimentRequest(BaseModel):
    text: str
    model: Optional[str] = "sentiment-analysis-v2"

class CreditRiskRequest(BaseModel):
    payment_history_score: float
    total_spent: int
    credit_limit: int
    account_age_days: int
    current_terms: int
    requested_terms: int
    risk_rating: str


@app.post("/embed")
@app.post("/embeddings")
async def embed(req: EmbedRequest):
    """Generate a 384-dimensional sentence embedding."""
    try:
        vec = embedder.encode(req.text, normalize_embeddings=True).tolist()
        return {"embedding": vec, "model": "all-MiniLM-L6-v2", "dimensions": len(vec)}
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))


@app.post("/analyze-sentiment")
async def analyze_sentiment(req: SentimentRequest):
    """Analyse sentiment of text, returning score in [-1, +1]."""
    try:
        result = sentiment_pipe(req.text[:512])[0]  # truncate to model max
        raw_score = result["score"]
        score = raw_score if result["label"] == "POSITIVE" else -raw_score
        return {
            "sentiment_score": score,
            "confidence": raw_score,
            "emotions": [],
            "urgent_keywords": [],
        }
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))


@app.post("/predict-credit-risk")
async def predict_credit_risk(req: CreditRiskRequest):
    """
    Rule-enhanced logistic score for net-terms credit risk.
    Returns ml_risk_score in [0, 1] where 1 = highest risk.
    """
    score = 0.0
    if req.payment_history_score < 60:  score += 0.30
    elif req.payment_history_score < 80: score += 0.15
    if req.account_age_days < 90:  score += 0.20
    elif req.account_age_days < 180: score += 0.10
    exposure = req.total_spent / max(req.credit_limit, 1)
    if exposure > 1.5:   score += 0.25
    elif exposure > 1.0: score += 0.15
    if req.risk_rating == "high":   score += 0.30
    elif req.risk_rating == "medium": score += 0.15
    delta = req.requested_terms - req.current_terms
    if delta > 30: score += 0.20
    elif delta > 15: score += 0.10
    score = min(score, 1.0)
    return {"ml_risk_score": score, "confidence": 0.85}


@app.get("/health")
async def health():
    return {"status": "ok", "service": "ml-sidecar"}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8000)
