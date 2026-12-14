use anyhow::{bail, Result};
use llama_cpp_2::{
    context::params::LlamaContextParams,
    llama_backend::LlamaBackend,
    llama_batch::LlamaBatch,
    model::{params::LlamaModelParams, LlamaModel},
    sampling::LlamaSampler,
};
use std::{num::NonZeroU32, path::PathBuf};

pub struct Engine {
    backend: LlamaBackend,
    model: LlamaModel,
    n_ctx: u32,
}

fn chatml(system: &str, user: &str) -> String {
    format!(
        "<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n"
    )
}

impl Engine {
    pub fn load(model_path: &PathBuf, n_ctx: u32) -> Result<Self> {
        let backend = LlamaBackend::init()?;
        let params = LlamaModelParams::default();
        let model = LlamaModel::load_from_file(&backend, model_path, &params)?;
        Ok(Self { backend, model, n_ctx })
    }

    pub fn generate(&self, system: &str, user: &str, max_tokens: usize) -> Result<String> {
        let prompt = chatml(system, user);
        let tokens = self.model.vocab().tokenize(prompt.as_bytes(), true, true);
        let mut ctx_params = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(self.n_ctx));
        let mut ctx = self.model.new_context(&self.backend, ctx_params)?;
        let mut batch = LlamaBatch::new(2048, 1);
        if tokens.is_empty() { bail!("empty prompt"); }
        let last = tokens.len() as i32 - 1;
        for (i, token) in (0..).zip(tokens) {
            batch.add(token, i, &[0], i == last)?;
        }
        ctx.decode(&mut batch)?;
        let mut n_cur = batch.n_tokens();
        let mut sampler = LlamaSampler::chain_simple([LlamaSampler::greedy()]);
        let mut out_bytes: Vec<u8> = Vec::new();
        for _ in 0..max_tokens {
            let token = sampler.sample(&ctx, batch.n_tokens() - 1);
            sampler.accept(token);
            if self.model.vocab().is_eog(token) { break; }
            let bytes = self.model.vocab().token_to_piece(token, true, None);
            out_bytes.extend_from_slice(&bytes);
            batch.clear();
            batch.add(token, n_cur, &[0], true)?;
            n_cur += 1;
            ctx.decode(&mut batch)?;
        }
        Ok(String::from_utf8_lossy(&out_bytes).trim().to_string())
    }
}
