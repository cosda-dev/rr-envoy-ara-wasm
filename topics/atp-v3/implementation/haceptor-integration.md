# Tích hợp ATP 3.0 với Haceptor

## Tổng quan

Haceptor là lõi vận hành của hệ sinh thái Alli, chịu trách nhiệm tính toán và cập nhật ATP 3.0 cho tất cả các thực thể thông minh (IE). Tài liệu này mô tả chi tiết cách tích hợp ATP 3.0 vào Haceptor.

## Kiến trúc tích hợp

```
Haceptor Core
├── ATP Engine
│   ├── Calculator Module
│   ├── S-B3R Tracker
│   ├── Confu 9 Validator
│   └── Entity Registry
├── Data Layer
│   ├── ATP Database
│   ├── Relationship Graph
│   └── Event Log
└── API Layer
    ├── ATP Query API
    ├── Entity Management API
    └── S-B3R Streaming API
```

## 1. Cấu trúc dữ liệu

### Entity Schema

```json
{
  "entity_id": "allia:uuid",
  "entity_type": "Allia|Alliah|Alliag|Allix|Allio|...",
  "owner_id": "allia:parent_uuid",
  "atp_score": 750.5,
  "components": {
    "E": 600,
    "C": 800,
    "A": 700,
    "S": 50
  },
  "weights": {
    "E": 0.25,
    "C": 0.25,
    "A": 0.25,
    "S": 0.25
  },
  "last_updated": "2026-03-20T10:30:00Z",
  "metadata": {
    "creation_date": "2026-01-01T00:00:00Z",
    "confu9_version": "3.0",
    "fam_level": 2
  }
}
```

### Relationship Schema

```json
{
  "relationship_id": "rel:uuid",
  "parent_id": "allia:parent_uuid",
  "child_id": "allia:child_uuid",
  "relationship_type": "ownership|management|membership",
  "s_b3r_flows": {
    "B": 100,
    "R": -20,
    "Rp": -15,
    "Rt": 10
  },
  "active": true,
  "created_date": "2026-01-01T00:00:00Z"
}
```

## 2. Module tính toán ATP

### Calculator Module

```python
class ATPEngine:
    def __init__(self):
        self.entity_registry = EntityRegistry()
        self.s_b3r_tracker = S_B3RTracker()
        self.confu9_validator = Confu9Validator()
    
    def calculate_atp(self, entity_id: str) -> float:
        entity = self.entity_registry.get(entity_id)
        weights = self.get_weights(entity.entity_type)
        
        # Tính toán từng thành phần
        E = self.calculate_E(entity)
        C = self.calculate_C(entity)
        A = self.calculate_A(entity)
        S = self.s_b3r_tracker.calculate_S_B3R(entity_id)
        
        # Áp dụng công thức ATP
        atp = (E * weights['E'] + 
               C * weights['C'] + 
               A * weights['A'] + 
               S * weights['S'])
        
        return atp
    
    def get_weights(self, entity_type: str) -> dict:
        weight_map = {
            'Alliha': {'E': 0.20, 'C': 0.35, 'A': 0.25, 'S': 0.20},
            'Allia': {'E': 0.25, 'C': 0.25, 'A': 0.25, 'S': 0.25},
            'Allio': {'E': 0.20, 'C': 0.30, 'A': 0.20, 'S': 0.30},
            'Allix': {'E': 0.35, 'C': 0.15, 'A': 0.20, 'S': 0.30}
        }
        return weight_map.get(entity_type, weight_map['Allia'])
```

### S-B3R Tracker

```python
class S_B3RTracker:
    def __init__(self):
        self.relationship_graph = RelationshipGraph()
        self.event_stream = EventStream()
    
    def calculate_S_B3R(self, entity_id: str) -> float:
        # Lấy tất cả mối quan hệ
        relationships = self.relationship_graph.get_all_relationships(entity_id)
        
        total_b3r = 0
        
        for rel in relationships:
            if rel.parent_id == entity_id:
                # Entity là parent, nhận từ child
                b3r = self.calculate_child_flow(rel.child_id)
            else:
                # Entity là child, nhận từ parent
                b3r = self.calculate_parent_flow(rel.parent_id)
            
            total_b3r += b3r
        
        return total_b3r
    
    def calculate_child_flow(self, child_id: str) -> float:
        child = self.entity_registry.get(child_id)
        # Tính toán B-R-Rp-Rt từ child
        return self.extract_b3r_from_events(child_id, direction='incoming')
    
    def calculate_parent_flow(self, parent_id: str) -> float:
        parent = self.entity_registry.get(parent_id)
        # Tính toán B-R-Rp-Rt cho parent
        return self.extract_b3r_from_events(parent_id, direction='outgoing')
```

## 3. Confu 9 Validator

```python
class Confu9Validator:
    def __init__(self):
        self.confu9_rules = self.load_confu9_rules()
    
    def calculate_C_score(self, entity: Entity) -> float:
        if entity.entity_type in ['Alliha', 'Alliah', 'Alliag']:
            return self.calculate_individual_confu9(entity)
        elif entity.entity_type in ['Allia', 'Allix', 'Alliar']:
            return self.calculate_tool_confu9(entity)
        else:  # IE-O
            return self.calculate_organization_confu9(entity)
    
    def calculate_individual_confu9(self, entity: Entity) -> float:
        scores = {
            'Nhan': self.calculate_humanity_score(entity),
            'Le': self.calculate_propriety_score(entity),
            'Nghia': self.calculate_righteousness_score(entity),
            'Tri': self.calculate_wisdom_score(entity),
            'Tin': self.calculate_trust_score(entity),
            'Luc': self.calculate_enability_score(entity),
            'Hoa': self.calculate_harmony_score(entity),
            'Nhan': self.calculate_stability_score(entity),
            'Tien': self.calculate_progress_score(entity)
        }
        
        # Công thức tính điểm C cho cá nhân
        return sum(scores.values()) / len(scores)
    
    def calculate_tool_confu9(self, entity: Entity) -> float:
        # Điểm C cho công cụ = điểm C của owner * hệ số tuân thủ
        owner = self.entity_registry.get(entity.owner_id)
        compliance_rate = self.calculate_compliance_rate(entity)
        return owner.components['C'] * compliance_rate
```

## 4. Event Processing

### Event Types

```python
class ATPEvent:
    ACTION_COMPLETED = "action_completed"
    VIOLATION_OCCURRED = "violation_occurred"
    RELATIONSHIP_CREATED = "relationship_created"
    RESOURCE_SHARED = "resource_shared"
    REPUTATION_CHANGED = "reputation_changed"
```

### Event Handler

```python
class ATPEventHandler:
    def __init__(self):
        self.atp_engine = ATPEngine()
        self.s_b3r_tracker = S_B3RTracker()
    
    def handle_event(self, event: Event):
        if event.type == ATPEvent.ACTION_COMPLETED:
            self.update_action_score(event)
        elif event.type == ATPEvent.VIOLATION_OCCURRED:
            self.update_confu9_score(event)
        elif event.type == ATPEvent.RELATIONSHIP_CREATED:
            self.update_relationship_graph(event)
        elif event.type == ATPEvent.RESOURCE_SHARED:
            self.update_s_b3r_flow(event)
        
        # Tính toán lại ATP cho các thực thể liên quan
        affected_entities = self.get_affected_entities(event)
        for entity_id in affected_entities:
            new_atp = self.atp_engine.calculate_atp(entity_id)
            self.update_atp_score(entity_id, new_atp)
```

## 5. API Layer

### ATP Query API

```python
@app.route('/api/v1/atp/<entity_id>')
def get_atp_score(entity_id: str):
    entity = atp_engine.get_entity(entity_id)
    return {
        'entity_id': entity_id,
        'atp_score': entity.atp_score,
        'components': entity.components,
        'rank': atp_engine.get_rank(entity_id),
        'last_updated': entity.last_updated
    }

@app.route('/api/v1/atp/<entity_id>/history')
def get_atp_history(entity_id: str):
    history = atp_engine.get_atp_history(entity_id, days=30)
    return {
        'entity_id': entity_id,
        'history': history,
        'trend': calculate_trend(history)
    }
```

### Entity Management API

```python
@app.route('/api/v1/entities', methods=['POST'])
def create_entity():
    data = request.json
    entity = Entity(
        entity_type=data['type'],
        owner_id=data.get('owner_id'),
        metadata=data.get('metadata', {})
    )
    
    atp_engine.register_entity(entity)
    initial_atp = atp_engine.calculate_atp(entity.entity_id)
    
    return {
        'entity_id': entity.entity_id,
        'initial_atp': initial_atp,
        'status': 'created'
    }
```

## 6. Cập nhật thời gian thực

### Real-time Updates

```python
class ATPRealtimeUpdater:
    def __init__(self):
        self.event_stream = EventStream()
        self.websocket_manager = WebSocketManager()
    
    async def process_events(self):
        async for event in self.event_stream:
            # Xử lý sự kiện
            affected_entities = self.process_atp_event(event)
            
            # Gửi cập nhật real-time
            for entity_id in affected_entities:
                await self.send_atp_update(entity_id)
    
    async def send_atp_update(self, entity_id: str):
        entity = atp_engine.get_entity(entity_id)
        update = {
            'type': 'atp_update',
            'entity_id': entity_id,
            'atp_score': entity.atp_score,
            'timestamp': datetime.utcnow().isoformat()
        }
        
        await self.websocket_manager.broadcast_to_entity(entity_id, update)
```

## 7. Optimizations

### Caching Strategy

```python
class ATPCache:
    def __init__(self):
        self.redis_client = redis.Redis()
        self.cache_ttl = 300  # 5 phút
    
    def get_atp_score(self, entity_id: str) -> float:
        cached = self.redis_client.get(f"atp:{entity_id}")
        if cached:
            return float(cached)
        
        # Tính toán nếu không có trong cache
        atp_score = self.atp_engine.calculate_atp(entity_id)
        self.redis_client.setex(f"atp:{entity_id}", self.cache_ttl, atp_score)
        
        return atp_score
    
    def invalidate_cache(self, entity_id: str):
        self.redis_client.delete(f"atp:{entity_id}")
        # Invalidates cache cho các thực thể liên quan
        related_entities = self.get_related_entities(entity_id)
        for related_id in related_entities:
            self.redis_client.delete(f"atp:{related_id}")
```

## 8. Monitoring & Analytics

### ATP Metrics

```python
class ATPMetrics:
    def track_atp_distribution(self):
        # Phân phối ATP theo loại thực thể
        distribution = {}
        for entity_type in ENTITY_TYPES:
            entities = self.get_entities_by_type(entity_type)
            scores = [e.atp_score for e in entities]
            distribution[entity_type] = {
                'count': len(entities),
                'mean': statistics.mean(scores),
                'median': statistics.median(scores),
                'std_dev': statistics.stdev(scores) if len(scores) > 1 else 0
            }
        return distribution
    
    def track_s_b3r_flows(self):
        # Theo dõi luồng S-B3R trong hệ thống
        flows = self.s_b3r_tracker.get_all_flows()
        return self.analyze_flow_patterns(flows)
```

## 9. Testing

### Unit Tests

```python
class TestATPEngine(unittest.TestCase):
    def setUp(self):
        self.atp_engine = ATPEngine()
        self.test_entity = self.create_test_entity()
    
    def test_atp_calculation(self):
        atp_score = self.atp_engine.calculate_atp(self.test_entity.entity_id)
        self.assertIsInstance(atp_score, float)
        self.assertGreaterEqual(atp_score, 0)
        self.assertLessEqual(atp_score, 1000)
    
    def test_s_b3r_calculation(self):
        s_b3r = self.atp_engine.s_b3r_tracker.calculate_S_B3R(self.test_entity.entity_id)
        self.assertIsInstance(s_b3r, float)
```

## 10. Deployment

### Configuration

```yaml
# atp-engine.yaml
atp_engine:
  update_interval: 60s
  cache_ttl: 300s
  max_concurrent_calculations: 100

database:
  host: "atp-db.internal"
  port: 5432
  name: "atp_v3"

redis:
  host: "atp-cache.internal"
  port: 6379
  db: 0

monitoring:
  metrics_port: 9090
  health_check_interval: 30s
```

### Deployment Script

```bash
#!/bin/bash
# deploy-atp-engine.sh

kubectl apply -f atp-engine-config.yaml
kubectl apply -f atp-engine-deployment.yaml
kubectl apply -f atp-engine-service.yaml

echo "ATP Engine deployed successfully"
```