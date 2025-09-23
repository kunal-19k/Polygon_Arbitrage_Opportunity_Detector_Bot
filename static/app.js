
class ArbitrageDashboard {
    constructor() {
        this.opportunities = [];
        this.stats = null;
        this.isLoading = false;
        
        this.initializeElements();
        this.bindEvents();
        this.loadInitialData();
        this.startAutoRefresh();
    }
    
    initializeElements() {
        this.totalOpportunitiesEl = document.getElementById('total-opportunities');
        this.totalProfitEl = document.getElementById('total-profit');
        this.botStatusEl = document.getElementById('bot-status');
        this.opportunitiesContainer = document.getElementById('opportunities-container');
        this.refreshBtn = document.getElementById('refresh-btn');
        this.limitSelect = document.getElementById('limit-select');
    }
    
    bindEvents() {
        this.refreshBtn.addEventListener('click', () => this.refreshData());
        this.limitSelect.addEventListener('change', () => this.loadOpportunities());
    }
    
    async loadInitialData() {
        await Promise.all([
            this.loadStats(),
            this.loadOpportunities()
        ]);
    }
    
    async loadStats() {
        try {
            const response = await fetch('/api/stats');
            if (!response.ok) throw new Error('Failed to fetch stats');
            
            this.stats = await response.json();
            this.updateStatsDisplay();
        } catch (error) {
            console.error('Error loading stats:', error);
            this.showError('Failed to load statistics');
        }
    }
    
    async loadOpportunities() {
        if (this.isLoading) return;
        
        this.isLoading = true;
        this.showLoading();
        
        try {
            const limit = this.limitSelect.value;
            const response = await fetch(`/api/opportunities?limit=${limit}`);
            if (!response.ok) throw new Error('Failed to fetch opportunities');
            
            this.opportunities = await response.json();
            this.renderOpportunities();
        } catch (error) {
            console.error('Error loading opportunities:', error);
            this.showError('Failed to load arbitrage opportunities');
        } finally {
            this.isLoading = false;
        }
    }
    
    updateStatsDisplay() {
        if (!this.stats) return;
        
        this.totalOpportunitiesEl.textContent = this.stats.total_opportunities;
        this.totalProfitEl.textContent = `${this.stats.total_potential_profit.toFixed(2)}`;
        
        // Update status based on recent activity
        const hasRecentOpportunities = this.stats.recent_opportunities.length > 0;
        this.botStatusEl.textContent = hasRecentOpportunities ? 'Active' : 'Monitoring';
        this.botStatusEl.className = hasRecentOpportunities ? 'stat-value status-active' : 'stat-value status-inactive';
    }
    
    renderOpportunities() {
        if (this.opportunities.length === 0) {
            this.opportunitiesContainer.innerHTML = `
                <div class="no-opportunities">
                    <h3>No arbitrage opportunities found</h3>
                    <p>The bot is actively monitoring DEXes for profitable opportunities.</p>
                </div>
            `;
            return;
        }
        
        const opportunitiesHtml = this.opportunities.map(opportunity => 
            this.renderOpportunityCard(opportunity)
        ).join('');
        
        this.opportunitiesContainer.innerHTML = `
            <div class="opportunities-list">
                ${opportunitiesHtml}
            </div>
        `;
    }
    
    renderOpportunityCard(opportunity) {
        const isProfitable = opportunity.net_profit_usd > 0;
        const profitClass = isProfitable ? 'profit-badge' : 'profit-badge profit-negative';
        const profitText = isProfitable ? `+${opportunity.net_profit_usd.toFixed(2)}` : `${opportunity.net_profit_usd.toFixed(2)}`;
        
        return `
            <div class="opportunity-card">
                <div class="opportunity-header">
                    <div class="token-pair">${opportunity.token_pair}</div>
                    <div class="${profitClass}">${profitText}</div>
                </div>
                
                <div class="opportunity-details">
                    <div class="detail-item">
                        <div class="detail-label">Buy Price</div>
                        <div class="detail-value">${opportunity.buy_price.toFixed(4)}</div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Sell Price</div>
                        <div class="detail-value">${opportunity.sell_price.toFixed(4)}</div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Price Diff</div>
                        <div class="detail-value">${opportunity.price_difference_percent.toFixed(2)}%</div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Trade Amount</div>
                        <div class="detail-value">${opportunity.trade_amount} ETH</div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Gas Cost</div>
                        <div class="detail-value">${opportunity.gas_cost_usd.toFixed(2)}</div>
                    </div>
                    <div class="detail-item">
                        <div class="detail-label">Gross Profit</div>
                        <div class="detail-value">${opportunity.estimated_profit_usd.toFixed(2)}</div>
                    </div>
                </div>
                
                <div class="dex-route">
                    <span class="dex-name">${opportunity.buy_dex}</span>
                    <span class="arrow">→</span>
                    <span class="dex-name">${opportunity.sell_dex}</span>
                </div>
                
                <div class="timestamp">
                    ${this.formatTimestamp(opportunity.timestamp)}
                </div>
            </div>
        `;
    }
    
    formatTimestamp(timestamp) {
        const date = new Date(timestamp);
        return date.toLocaleString('en-US', {
            year: 'numeric',
            month: 'short',
            day: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit'
        });
    }
    
    showLoading() {
        this.opportunitiesContainer.innerHTML = '<div class="loading">Loading opportunities...</div>';
    }
    
    showError(message) {
        this.opportunitiesContainer.innerHTML = `
            <div class="no-opportunities">
                <h3>Error</h3>
                <p>${message}</p>
                <button onclick="dashboard.refreshData()" class="btn btn-primary" style="margin-top: 15px;">
                    Try Again
                </button>
            </div>
        `;
    }
    
    async refreshData() {
        await this.loadInitialData();
    }
    
    startAutoRefresh() {
        // Refresh data every 30 seconds
        setInterval(() => {
            this.refreshData();
        }, 30000);
    }
}

// Initialize dashboard when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    window.dashboard = new ArbitrageDashboard();
});

